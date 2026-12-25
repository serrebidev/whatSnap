package main

import (
	"fmt"
	"log"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"

	"go.mau.fi/whatsmeow/types"
)

// Logging out only ends the link to WhatsApp: the chats stay in the database,
// so the same number finds them again when it logs back in. Nothing in those
// tables says whose they are, so another number must not be linked over them:
// the database keeps its owner, and pairing anybody else clears it first.

const (
	dataOwnerKey    = "data_owner"     // the phone number the stored chats belong to
	dataOwnerLIDKey = "data_owner_lid" // and its LID, which survives a change of number
	clearedSuffix   = ".cleared-"
)

func (acc *Account) setting(key string) string {
	var v string
	acc.db.QueryRow(`SELECT CAST(value AS TEXT) FROM app_settings WHERE key = ?`, key).Scan(&v)
	return v
}

// lidOf is the LID user known for a phone number, or "".
func (acc *Account) lidOf(phone string) string {
	var lid string
	acc.db.QueryRow(`SELECT lid FROM whatsmeow_lid_map WHERE pn = ?`, phone).Scan(&lid)
	return lid
}

func writeDataOwner(tx sqlExecer, phone, lid string) error {
	for key, v := range map[string]string{dataOwnerKey: phone, dataOwnerLIDKey: lid} {
		if _, err := tx.Exec(`INSERT INTO app_settings (key, value) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value`, key, v); err != nil {
			return err
		}
	}
	return nil
}

// sentByAnother reports whether the stored chats hold messages sent from a
// different account than this one, for data whose owner was never written
// down. known is false if there are no sent messages to tell by.
func (acc *Account) sentByAnother(phone, lid string) (another, known bool, err error) {
	rows, err := acc.db.Query(`SELECT DISTINCT sender_jid FROM messages WHERE from_me = 1
		AND COALESCE(media_type, '') NOT IN ('call', 'system')
		AND (sender_jid LIKE '%@s.whatsapp.net' OR sender_jid LIKE '%@lid')`)
	if err != nil {
		return false, false, err
	}
	defer rows.Close()
	for rows.Next() {
		var s string
		if err := rows.Scan(&s); err != nil {
			return false, false, err
		}
		jid, err := types.ParseJID(s)
		if err != nil {
			continue
		}
		known = true
		if jid.Server == types.HiddenUserServer {
			another = another || jid.User != lid
		} else {
			another = another || jid.User != phone
		}
	}
	return another, known, rows.Err()
}

// noteDataOwner writes down whose chats these are, for an account linked
// before that was kept. Chats that are already mixed get no owner: they can't
// be told apart, and the next login then clears them.
func (acc *Account) noteDataOwner(own, ownLID types.JID) {
	lid := ownLID.User
	if lid == "" {
		lid = acc.lidOf(own.User)
	}
	if owner := acc.setting(dataOwnerKey); owner == own.User && (lid == "" || acc.setting(dataOwnerLIDKey) == lid) {
		return
	} else if owner == "" {
		if another, _, err := acc.sentByAnother(own.User, lid); err != nil || another {
			log.Println("The stored chats hold messages of more than one account")
			return
		}
	}
	if err := acc.writeTogether(func(tx sqlExecer) error { return writeDataOwner(tx, own.User, lid) }); err != nil {
		log.Println("Couldn't note the owner of the stored chats:", err)
	}
}

// belongsTo reports whether the stored chats are this account's (or there are
// none).
func (acc *Account) belongsTo(phone, lid string) (bool, error) {
	if owner := acc.setting(dataOwnerKey); owner != "" {
		return owner == phone || lid != "" && acc.setting(dataOwnerLIDKey) == lid, nil
	}
	another, known, err := acc.sentByAnother(phone, lid)
	if err != nil || known {
		return !another, err
	}
	var chats int
	err = acc.db.QueryRow(`SELECT (SELECT COUNT(*) FROM chats) + (SELECT COUNT(*) FROM messages)`).Scan(&chats)
	return chats == 0, err
}

// beforePairing runs when the phone has approved a login, before anything of
// the new link is stored. It makes sure the database is this account's, and
// refuses the login if the old account's chats can't be cleared.
func (acc *Account) beforePairing(jid types.JID, _, _ string) bool {
	phone, lid := jid.User, acc.lidOf(jid.User)
	ours, err := acc.belongsTo(phone, lid)
	if err == nil && ours {
		err = acc.writeTogether(func(tx sqlExecer) error { return writeDataOwner(tx, phone, lid) })
	} else if err == nil {
		log.Println("Another account is logging in: clearing the old one's chats")
		err = acc.clearAccountData(phone, lid)
	}
	if err != nil {
		log.Println("Login refused, the stored chats couldn't be prepared:", err)
		acc.broadcastEvent("error", map[string]string{"message": "Couldn't clear the chats of the account used before, so the login was stopped: " + err.Error()})
		return false
	}
	return true
}

// clearAccountData deletes everything stored for the account before and gives
// the database its new owner, all or nothing. whatsmeow's own tables go with
// its device.
func (acc *Account) clearAccountData(phone, lid string) error {
	rows, err := acc.db.Query(`SELECT name FROM sqlite_master WHERE type = 'table'
		AND name NOT LIKE 'sqlite\_%' ESCAPE '\' AND name NOT LIKE 'whatsmeow\_%' ESCAPE '\' AND name != 'app_settings'`)
	if err != nil {
		return err
	}
	var tables []string
	for rows.Next() {
		var name string
		if err := rows.Scan(&name); err != nil {
			rows.Close()
			return err
		}
		tables = append(tables, name)
	}
	if err := rows.Close(); err != nil {
		return err
	}
	err = acc.writeTogether(func(tx sqlExecer) error {
		for _, name := range tables {
			if _, err := tx.Exec(fmt.Sprintf(`DELETE FROM %q`, name)); err != nil {
				return fmt.Errorf("clearing %s: %w", name, err)
			}
		}
		// The migration marks are about the database, not the account.
		if _, err := tx.Exec(`DELETE FROM app_settings WHERE key NOT LIKE 'migration:%'`); err != nil {
			return err
		}
		return writeDataOwner(tx, phone, lid)
	})
	if err != nil {
		return err
	}
	acc.forgetAccountInMemory()
	acc.discardMedia()
	return nil
}

// discardMedia moves the downloaded media and photos aside at once, so the new
// account starts empty, and deletes them in the background.
func (acc *Account) discardMedia() {
	dir := acc.mediaBaseDir()
	if err := os.Rename(dir, dir+clearedSuffix+strconv.FormatInt(time.Now().UnixNano(), 10)); err != nil {
		// A file of it is open: delete what can be deleted.
		log.Println("Couldn't move the old media aside:", err)
		os.RemoveAll(dir)
	}
	for _, sub := range []string{"media", "avatars", "outgoing"} {
		os.MkdirAll(filepath.Join(dir, sub), 0755)
	}
	go acc.removeDiscardedMedia()
}

// removeDiscardedMedia deletes what discardMedia moved aside, also what an
// earlier run didn't get to.
func (acc *Account) removeDiscardedMedia() {
	dir := acc.mediaBaseDir()
	entries, err := os.ReadDir(filepath.Dir(dir))
	if err != nil {
		return
	}
	for _, e := range entries {
		if e.IsDir() && strings.HasPrefix(e.Name(), filepath.Base(dir)+clearedSuffix) {
			if err := os.RemoveAll(filepath.Join(filepath.Dir(dir), e.Name())); err != nil {
				log.Println("Couldn't delete old media:", err)
			}
		}
	}
}

// forgetAccountInMemory drops what is remembered about the chats and people of
// the account before. What hangs on the client is new with the client.
func (acc *Account) forgetAccountInMemory() {
	acc.invalidateDisplayNames()
	for _, m := range []*sync.Map{
		&acc.businessNameLookups, &acc.knownBusinesses, &acc.emptyChatHistoryAsked, &acc.subgroupParents,
		&acc.pendingGroupDeletes, &acc.sentGroupHistory, &acc.mediaRetryFailures, &acc.pendingAutoOpens, &acc.presenceSubscribed,
	} {
		m.Clear()
	}
	locked := func(mu sync.Locker, f func()) {
		mu.Lock()
		defer mu.Unlock()
		f()
	}
	locked(&acc.usernames, func() { acc.usernames.byJID = map[string]string{} })
	locked(&acc.joinedGroupsMu, func() { acc.joinedGroups = nil })
	locked(&acc.groupListMu, func() { acc.groupListCached, acc.groupListFetched = nil, time.Time{} })
	locked(&acc.followedChannelsMu, func() { acc.followedChannelsLast = time.Time{} })
	locked(&acc.channelFetchMu, func() {
		acc.channelFreshUntil = map[string]time.Time{}
		acc.channelGapChecked = map[string]map[int64]bool{}
	})
	locked(&acc.blocklistSyncMu, func() { acc.blocklistSyncedFor, acc.blocklistDHash = nil, "" })
	locked(&acc.groupSizesMu, func() { acc.groupSizes = map[types.JID]int{} })
	locked(&acc.avatarQueue, func() { acc.avatarQueue.pending, acc.avatarQueue.queued = nil, map[string]bool{} })
	locked(&acc.retryMu, func() { acc.retryAttempts, acc.retryNextAt = map[string]int{}, map[string]time.Time{} })
	locked(&acc.pendingAlbumsMu, func() { acc.pendingAlbums = map[string]*pendingAlbum{} })
	locked(&acc.pendingResendsMu, func() { acc.pendingResends = nil })
	locked(&acc.joinableCallsMu, func() { acc.joinableCalls = nil })
	locked(&acc.rowShapes.mu, func() { acc.rowShapes.key, acc.rowShapes.rows = "", nil })
}
