package main

import (
	"os"
	"path/filepath"
	"testing"
	"time"

	"go.mau.fi/whatsmeow/types"
)

const ownerA, ownerB = "5511900000001", "5511900000002"

func pn(user string) types.JID { return types.NewJID(user, types.DefaultUserServer) }

func ownerTestAccount(t *testing.T) *Account {
	t.Helper()
	a := newAccount("default", filepath.Join(t.TempDir(), "a.db"))
	var err error
	if a.db, err = openSQLite(a.dbPath, nil); err != nil {
		t.Fatal(err)
	}
	if err = a.migrateDB(); err != nil {
		t.Fatal(err)
	}
	if _, err = a.db.Exec(`CREATE TABLE IF NOT EXISTS whatsmeow_lid_map (lid TEXT PRIMARY KEY, pn TEXT UNIQUE NOT NULL)`); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { a.cancel(); a.db.Close() })
	return a
}

// fillAs stores a chat the way an account that sent from it leaves it.
func fillAs(t *testing.T, a *Account, sender string) {
	t.Helper()
	for _, q := range []string{
		`INSERT OR REPLACE INTO chats (jid, name, timestamp) VALUES ('5511999990000@s.whatsapp.net', 'Old friend', 5)`,
		`INSERT OR REPLACE INTO messages (id, jid, from_me, text, timestamp, sender_jid) VALUES ('m-` + sender + `', '5511999990000@s.whatsapp.net', 1, 'hi', 5, '` + sender + `')`,
		`INSERT OR REPLACE INTO contacts_cache (jid) VALUES ('5511999990000@s.whatsapp.net')`,
		`INSERT OR REPLACE INTO app_settings (key, value) VALUES ('chat_lock_secret_code', 'x')`,
	} {
		if _, err := a.db.Exec(q); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.WriteFile(filepath.Join(a.mediaDir(), "photo.jpg"), []byte("x"), 0o600); err != nil {
		t.Fatal(err)
	}
}

func left(t *testing.T, a *Account) (n int) {
	t.Helper()
	if err := a.db.QueryRow(`SELECT (SELECT COUNT(*) FROM chats) + (SELECT COUNT(*) FROM messages) + (SELECT COUNT(*) FROM contacts_cache)
		+ (SELECT COUNT(*) FROM app_settings WHERE key = 'chat_lock_secret_code')`).Scan(&n); err != nil {
		t.Fatal(err)
	}
	return n
}

func TestAnotherNumberDoesNotSeeTheOldChats(t *testing.T) {
	a := ownerTestAccount(t)
	if !a.beforePairing(pn(ownerA), "", "") {
		t.Fatal("first login refused")
	}
	fillAs(t, a, ownerA+"@s.whatsapp.net")
	a.joinedGroups = map[string]bool{"1@g.us": true}
	if !a.beforePairing(pn(ownerB), "", "") {
		t.Fatal("second login refused")
	}
	if n := left(t, a); n != 0 {
		t.Errorf("%d rows of the old account are left", n)
	}
	if len(a.buildChatsListRows(t)) != 0 || a.joinedGroups != nil {
		t.Error("the old account is still in the chat list or in memory")
	}
	if _, err := os.Stat(filepath.Join(a.mediaDir(), "photo.jpg")); err == nil {
		t.Error("the old account's photo is left")
	}
	if _, err := os.Stat(a.mediaDir()); err != nil {
		t.Error("no media folder for the new account")
	}
	var done int
	a.db.QueryRow(`SELECT COUNT(*) FROM app_settings WHERE key LIKE 'migration:%'`).Scan(&done)
	if done == 0 {
		t.Error("the migration marks must stay")
	}
	deadline := time.Now().Add(5 * time.Second)
	for {
		old, _ := filepath.Glob(a.mediaBaseDir() + clearedSuffix + "*")
		if len(old) == 0 {
			break
		}
		if time.Now().After(deadline) {
			t.Fatal("the old media folder was not deleted")
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func (acc *Account) buildChatsListRows(t *testing.T) []string {
	var out []string
	rows, err := acc.db.Query(`SELECT jid FROM chats`)
	if err != nil {
		t.Fatal(err)
	}
	defer rows.Close()
	for rows.Next() {
		var j string
		rows.Scan(&j)
		out = append(out, j)
	}
	return out
}

func TestTheSameNumberKeepsItsChats(t *testing.T) {
	a := ownerTestAccount(t)
	a.beforePairing(pn(ownerA), "", "")
	fillAs(t, a, ownerA+"@s.whatsapp.net")
	again := pn(ownerA)
	again.Device = 7
	if !a.beforePairing(again, "", "") || left(t, a) != 4 {
		t.Errorf("rows left %d, want 4", left(t, a))
	}
}

func TestAChangedNumberOfTheSameAccountKeepsItsChats(t *testing.T) {
	a := ownerTestAccount(t)
	a.beforePairing(pn(ownerA), "", "")
	fillAs(t, a, ownerA+"@s.whatsapp.net")
	// the new number took over the old one's LID
	a.db.Exec(`INSERT INTO app_settings (key, value) VALUES (?, '77') ON CONFLICT(key) DO UPDATE SET value = excluded.value`, dataOwnerLIDKey)
	a.db.Exec(`INSERT INTO whatsmeow_lid_map (lid, pn) VALUES ('77', ?)`, ownerB)
	if !a.beforePairing(pn(ownerB), "", "") || left(t, a) != 4 {
		t.Errorf("rows left %d, want 4", left(t, a))
	}
}

// Data from before the owner was written down: its own sent messages tell.
func TestDataWithoutAnOwner(t *testing.T) {
	for _, c := range []struct {
		name    string
		senders []string
		login   string
		want    int
	}{
		{"same number", []string{ownerA + "@s.whatsapp.net"}, ownerA, 4},
		{"same number, sent by LID", []string{"77@lid"}, ownerA, 4},
		{"another number", []string{ownerA + "@s.whatsapp.net"}, ownerB, 0},
		{"already mixed", []string{ownerA + "@s.whatsapp.net", ownerB + "@s.whatsapp.net"}, ownerB, 0},
	} {
		t.Run(c.name, func(t *testing.T) {
			a := ownerTestAccount(t)
			a.db.Exec(`INSERT INTO whatsmeow_lid_map (lid, pn) VALUES ('77', ?)`, ownerA)
			for _, s := range c.senders {
				fillAs(t, a, s)
			}
			if !a.beforePairing(pn(c.login), "", "") {
				t.Fatal("login refused")
			}
			if n := left(t, a); n != c.want {
				t.Errorf("rows left %d, want %d", n, c.want)
			}
		})
	}
}

// A linked account whose data is mixed is not written down as its owner, so
// that its next login clears it.
func TestNotingTheOwnerOfALinkedAccount(t *testing.T) {
	a := ownerTestAccount(t)
	fillAs(t, a, ownerA+"@s.whatsapp.net")
	a.noteDataOwner(pn(ownerA), types.JID{})
	if got := a.setting(dataOwnerKey); got != ownerA {
		t.Errorf("owner %q", got)
	}
	b := ownerTestAccount(t)
	fillAs(t, b, ownerA+"@s.whatsapp.net")
	b.noteDataOwner(pn(ownerB), types.JID{})
	if got := b.setting(dataOwnerKey); got != "" {
		t.Errorf("mixed data was given the owner %q", got)
	}
}

// If the old data can't be cleared, the login is refused rather than mixed.
func TestLoginIsRefusedWhenTheOldDataCannotBeCleared(t *testing.T) {
	a := ownerTestAccount(t)
	a.beforePairing(pn(ownerA), "", "")
	fillAs(t, a, ownerA+"@s.whatsapp.net")
	a.db.Exec(`CREATE TRIGGER no_delete BEFORE DELETE ON messages BEGIN SELECT RAISE(ABORT, 'no'); END`)
	if a.beforePairing(pn(ownerB), "", "") {
		t.Error("the login went on over the old account's data")
	}
	if n := left(t, a); n != 4 {
		t.Errorf("rows left %d, want all 4", n)
	}
}
