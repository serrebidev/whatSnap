package main

import (
	"context"
	"encoding/json"
	"net"
	"sort"
	"strconv"
	"strings"
	"time"

	"go.mau.fi/whatsmeow/appstate"
	"go.mau.fi/whatsmeow/proto/waSyncAction"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

type ChatListData struct {
	ID     string   `json:"id"`
	Name   string   `json:"name"`
	JID    string   `json:"jid"`
	JIDs   []string `json:"jids"`
	Member bool     `json:"member"`
}

type FavoriteData struct {
	JID      string `json:"jid"`
	Favorite bool   `json:"favorite"`
}

func shownListType(t waSyncAction.LabelEditAction_ListType) bool {
	switch t {
	case waSyncAction.LabelEditAction_CUSTOM, waSyncAction.LabelEditAction_NONE, waSyncAction.LabelEditAction_PREDEFINED:
		return true
	}
	return false
}

func (acc *Account) noteLabelEdit(v *events.LabelEdit) {
	if v.Action == nil || v.LabelID == "" {
		return
	}
	acc.listsMu.Lock()
	if v.Action.GetDeleted() {
		acc.db.Exec(`DELETE FROM chat_lists WHERE id = ?`, v.LabelID)
		acc.db.Exec(`DELETE FROM chat_list_members WHERE list_id = ?`, v.LabelID)
	} else if raw, err := proto.Marshal(v.Action); err == nil {
		acc.db.Exec(`INSERT OR REPLACE INTO chat_lists (id, action) VALUES (?, ?)`, v.LabelID, raw)
	}
	acc.listsMu.Unlock()
	acc.broadcastChatLists()
}

func (acc *Account) noteLabelChat(v *events.LabelAssociationChat) {
	if v.Action == nil || v.LabelID == "" || v.JID.IsEmpty() {
		return
	}
	acc.setListMember(v.LabelID, acc.appStateChatJID(v.JID.String()), v.Action.GetLabeled())
	acc.broadcastChatLists()
}

func (acc *Account) setListMember(id, jid string, member bool) {
	acc.listsMu.Lock()
	defer acc.listsMu.Unlock()
	if member {
		acc.db.Exec(`INSERT OR IGNORE INTO chat_list_members (list_id, jid) VALUES (?, ?)`, id, jid)
	} else {
		acc.db.Exec(`DELETE FROM chat_list_members WHERE list_id = ? AND jid = ?`, id, jid)
	}
}

func (acc *Account) noteFavorites(v *events.Favorites) {
	if v.Action == nil {
		return
	}
	var jids []string
	for _, f := range v.Action.GetFavorites() {
		if f.GetID() != "" {
			jids = append(jids, acc.appStateChatJID(f.GetID()))
		}
	}
	acc.storeFavorites(jids)
	acc.broadcastChatLists()
}

func (acc *Account) storeFavorites(jids []string) {
	acc.listsMu.Lock()
	defer acc.listsMu.Unlock()
	tx, err := acc.db.Begin()
	if err != nil {
		return
	}
	tx.Exec(`DELETE FROM chat_favorites`)
	for i, jid := range jids {
		tx.Exec(`INSERT OR IGNORE INTO chat_favorites (jid, position) VALUES (?, ?)`, jid, i)
	}
	tx.Commit()
}

func (acc *Account) storedFavorites() []string {
	jids := []string{}
	rows, err := acc.db.Query(`SELECT jid FROM chat_favorites ORDER BY position`)
	if err != nil {
		return jids
	}
	defer rows.Close()
	for rows.Next() {
		var jid string
		if rows.Scan(&jid) == nil {
			jids = append(jids, jid)
		}
	}
	return jids
}

type storedList struct {
	id     string
	action *waSyncAction.LabelEditAction
}

func (acc *Account) storedLists() []storedList {
	var lists []storedList
	rows, err := acc.db.Query(`SELECT id, action FROM chat_lists`)
	if err != nil {
		return nil
	}
	defer rows.Close()
	for rows.Next() {
		var id string
		var raw []byte
		if rows.Scan(&id, &raw) != nil {
			continue
		}
		var action waSyncAction.LabelEditAction
		if proto.Unmarshal(raw, &action) == nil {
			lists = append(lists, storedList{id, &action})
		}
	}
	return lists
}

func (acc *Account) findList(id string) *waSyncAction.LabelEditAction {
	for _, l := range acc.storedLists() {
		if l.id == id {
			return l.action
		}
	}
	return nil
}

func (acc *Account) chatListsPayload() map[string]interface{} {
	members := map[string][]string{}
	if rows, err := acc.db.Query(`SELECT list_id, jid FROM chat_list_members`); err == nil {
		for rows.Next() {
			var id, jid string
			if rows.Scan(&id, &jid) == nil {
				members[id] = append(members[id], jid)
			}
		}
		rows.Close()
	}
	type entry struct {
		order int64
		id    string
		item  map[string]interface{}
	}
	var entries []entry
	for _, l := range acc.storedLists() {
		if !shownListType(l.action.GetType()) || strings.TrimSpace(l.action.GetName()) == "" {
			continue
		}
		num, _ := strconv.ParseInt(l.id, 10, 64)
		order := num
		if l.action.OrderIndex != nil {
			order = int64(l.action.GetOrderIndex())
		}
		jids := members[l.id]
		if jids == nil {
			jids = []string{}
		}
		entries = append(entries, entry{order, l.id, map[string]interface{}{
			"id": l.id, "name": l.action.GetName(), "jids": jids,
		}})
	}
	sort.Slice(entries, func(i, j int) bool {
		if entries[i].order != entries[j].order {
			return entries[i].order < entries[j].order
		}
		return entries[i].id < entries[j].id
	})
	lists := make([]map[string]interface{}, 0, len(entries))
	for _, e := range entries {
		lists = append(lists, e.item)
	}
	return map[string]interface{}{"favorites": acc.storedFavorites(), "lists": lists}
}

func (acc *Account) broadcastChatLists() {
	acc.broadcastEvent("chat_lists", acc.chatListsPayload())
}

func (acc *Account) handleGetChatLists(conn net.Conn) {
	acc.sendEvent(conn, "chat_lists", acc.chatListsPayload())
}

func (acc *Account) listError(what string, err error) {
	acc.broadcastEvent("error", map[string]string{"message": "Couldn't " + what + ": " + err.Error()})
}

func (acc *Account) handleSetFavorite(conn net.Conn, raw json.RawMessage) {
	var data FavoriteData
	if err := json.Unmarshal(raw, &data); err != nil || data.JID == "" {
		return
	}
	go func() {
		acc.favoritesSendMu.Lock()
		defer acc.favoritesSendMu.Unlock()
		var jids []string
		for _, jid := range acc.storedFavorites() {
			if jid != data.JID {
				jids = append(jids, jid)
			}
		}
		if data.Favorite {
			jids = append(jids, data.JID)
		}
		wire := make([]types.JID, 0, len(jids))
		for _, s := range jids {
			if jid, err := types.ParseJID(s); err == nil {
				wire = append(wire, acc.syncdChatJID(jid))
			}
		}
		if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildFavorites(wire)); err != nil {
			acc.listError("change your favorites", err)
			return
		}
		acc.storeFavorites(jids)
		acc.broadcastChatLists()
		acc.sendEvent(conn, "favorite_saved", map[string]interface{}{"jid": data.JID, "favorite": data.Favorite})
	}()
}

func (acc *Account) handleSetFavorites(conn net.Conn, raw json.RawMessage) {
	var data struct {
		JIDs []string `json:"jids"`
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		acc.favoritesSendMu.Lock()
		defer acc.favoritesSendMu.Unlock()
		seen := map[string]bool{}
		jids := make([]string, 0, len(data.JIDs))
		wire := make([]types.JID, 0, len(data.JIDs))
		for _, rawJID := range data.JIDs {
			s := strings.TrimSpace(rawJID)
			if s == "" || seen[s] {
				continue
			}
			if jid, err := types.ParseJID(s); err == nil {
				seen[s] = true
				jids = append(jids, s)
				wire = append(wire, acc.syncdChatJID(jid))
			}
		}
		if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildFavorites(wire)); err != nil {
			acc.listError("change your favorites", err)
			return
		}
		acc.storeFavorites(jids)
		acc.broadcastChatLists()
		acc.sendEvent(conn, "favorites_saved", map[string]interface{}{"favorites": jids})
	}()
}

func (acc *Account) handleCreateList(conn net.Conn, raw json.RawMessage) {
	var data ChatListData
	if err := json.Unmarshal(raw, &data); err != nil || strings.TrimSpace(data.Name) == "" {
		return
	}
	go func() {
		var maxID, maxOrder int64
		for _, l := range acc.storedLists() {
			if n, err := strconv.ParseInt(l.id, 10, 64); err == nil && n > maxID {
				maxID = n
			}
			if o := int64(l.action.GetOrderIndex()); o > maxOrder {
				maxOrder = o
			}
		}
		id := strconv.FormatInt(maxID+1, 10)
		action := &waSyncAction.LabelEditAction{
			Name:       proto.String(strings.TrimSpace(data.Name)),
			Deleted:    proto.Bool(false),
			OrderIndex: proto.Int32(int32(maxOrder + 1)),
			IsActive:   proto.Bool(true),
			Type:       waSyncAction.LabelEditAction_CUSTOM.Enum(),
		}
		if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildLabelEditAction(id, action)); err != nil {
			acc.listError("create the list", err)
			return
		}
		acc.noteLabelEdit(&events.LabelEdit{Timestamp: time.Now(), LabelID: id, Action: action})
		for _, jid := range data.JIDs {
			acc.sendListMember(id, jid, true)
		}
		acc.broadcastChatLists()
		acc.sendEvent(conn, "list_saved", map[string]interface{}{"id": id, "name": action.GetName(), "created": true})
	}()
}

func (acc *Account) handleRenameList(conn net.Conn, raw json.RawMessage) {
	var data ChatListData
	if err := json.Unmarshal(raw, &data); err != nil || strings.TrimSpace(data.Name) == "" {
		return
	}
	go func() {
		old := acc.findList(data.ID)
		if old == nil {
			return
		}
		action := proto.Clone(old).(*waSyncAction.LabelEditAction)
		action.Name = proto.String(strings.TrimSpace(data.Name))
		if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildLabelEditAction(data.ID, action)); err != nil {
			acc.listError("rename the list", err)
			return
		}
		acc.noteLabelEdit(&events.LabelEdit{Timestamp: time.Now(), LabelID: data.ID, Action: action})
		acc.sendEvent(conn, "list_saved", map[string]interface{}{"id": data.ID, "name": action.GetName()})
	}()
}

func (acc *Account) handleDeleteList(conn net.Conn, raw json.RawMessage) {
	var data ChatListData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	go func() {
		old := acc.findList(data.ID)
		if old == nil {
			return
		}
		action := proto.Clone(old).(*waSyncAction.LabelEditAction)
		action.Deleted = proto.Bool(true)
		if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildLabelEditAction(data.ID, action)); err != nil {
			acc.listError("delete the list", err)
			return
		}
		acc.noteLabelEdit(&events.LabelEdit{Timestamp: time.Now(), LabelID: data.ID, Action: action})
		acc.sendEvent(conn, "list_deleted", map[string]interface{}{"id": data.ID, "name": old.GetName()})
	}()
}

func (acc *Account) handleSetListMember(conn net.Conn, raw json.RawMessage) {
	var data ChatListData
	if err := json.Unmarshal(raw, &data); err != nil || data.ID == "" {
		return
	}
	jids := data.JIDs
	if data.JID != "" {
		jids = append(jids, data.JID)
	}
	if len(jids) == 0 {
		return
	}
	go func() {
		var changed []string
		for _, jid := range jids {
			if acc.sendListMember(data.ID, jid, data.Member) {
				changed = append(changed, jid)
			}
		}
		if len(changed) == 0 {
			return
		}
		acc.broadcastChatLists()
		name := ""
		if l := acc.findList(data.ID); l != nil {
			name = l.GetName()
		}
		acc.sendEvent(conn, "list_member_saved", map[string]interface{}{
			"id": data.ID, "name": name, "jid": changed[0], "count": len(changed), "member": data.Member,
		})
	}()
}

func (acc *Account) sendListMember(id, chat string, member bool) bool {
	jid, err := types.ParseJID(chat)
	if err != nil {
		return false
	}
	if err := acc.sendAppStateWithRetry(context.Background(), appstate.BuildLabelChat(acc.syncdChatJID(jid), id, member)); err != nil {
		acc.listError("change the list", err)
		return false
	}
	acc.setListMember(id, chat, member)
	return true
}

func (acc *Account) handleGetCommonGroups(conn net.Conn, raw json.RawMessage) {
	var data JIDData
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	person, err := types.ParseJID(data.JID)
	if err != nil || person.Server == types.GroupServer {
		return
	}
	person = person.ToNonAD()
	twin := acc.storeTwin(person).ToNonAD()
	groups, err := acc.serverGroupList()
	if err != nil {
		acc.sendEvent(conn, "error", map[string]string{"message": "Couldn't load the groups in common: " + err.Error()})
		return
	}
	same := func(j types.JID) bool {
		j = j.ToNonAD()
		return !j.IsEmpty() && (j == person || (!twin.IsEmpty() && j == twin))
	}
	list := []map[string]string{}
	for _, g := range groups {
		if g.IsParent {
			continue
		}
		for _, p := range g.Participants {
			if same(p.JID) || same(p.PhoneNumber) || same(p.LID) {
				list = append(list, map[string]string{"jid": g.JID.String(), "name": g.Name})
				break
			}
		}
	}
	acc.sendEvent(conn, "common_groups", map[string]interface{}{"jid": data.JID, "groups": list})
}

// noteLabelReorder applies a label_reordering sync like WA Web's
// updateLabelsSortOrder: each known list takes its position in the order.
func (acc *Account) noteLabelReorder(act *waSyncAction.LabelReorderingAction) {
	ids := act.GetSortedLabelIDs()
	if len(ids) == 0 {
		return
	}
	pos := make(map[string]int32, len(ids))
	for i, id := range ids {
		pos[strconv.Itoa(int(id))] = int32(i)
	}
	acc.listsMu.Lock()
	for _, l := range acc.storedLists() {
		p, ok := pos[l.id]
		if !ok {
			continue
		}
		l.action.OrderIndex = proto.Int32(p)
		if raw, err := proto.Marshal(l.action); err == nil {
			acc.db.Exec(`INSERT OR REPLACE INTO chat_lists (id, action) VALUES (?, ?)`, l.id, raw)
		}
	}
	acc.listsMu.Unlock()
	acc.broadcastChatLists()
}
