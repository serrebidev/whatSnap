package main

import (
	"context"
	"path/filepath"
	"slices"
	"testing"
	"time"

	"go.mau.fi/whatsmeow/pqsignal"
	"go.mau.fi/whatsmeow/proto/waAdv"
	"go.mau.fi/whatsmeow/store"
	"go.mau.fi/whatsmeow/store/sqlstore"
	"go.mau.fi/whatsmeow/types"
)

// whatsmeow has no SQLite driver of its own to test its post-quantum tables
// with, so they are tested here, in a database like the accounts have.
func TestPostQuantumStore(t *testing.T) {
	ctx := t.Context()
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	db, err := openSQLite(filepath.Join(t.TempDir(), "test.db"), slices.Repeat([]byte{7}, 32))
	must(err)
	defer db.Close()
	container := sqlstore.NewWithDB(db, "sqlite", nil)
	must(container.Upgrade(ctx))
	must(container.Upgrade(ctx))
	newDevice := func(user string) *store.Device {
		device := container.NewDevice()
		jid := types.JID{User: user, Device: 2, Server: types.DefaultUserServer}
		device.ID = &jid
		device.Account = &waAdv.ADVSignedDeviceIdentity{
			Details: []byte{1}, AccountSignature: make([]byte, 64), AccountSignatureKey: make([]byte, 32), DeviceSignature: make([]byte, 64),
		}
		must(device.Save(ctx))
		return device
	}
	device, other := newDevice("1001"), newDevice("1002")

	sessions := func(d *store.Device) []string {
		t.Helper()
		found, err := d.PQ.GetExistingPQSessions(ctx, []string{"5_1:0", "5_1:3", "55_1:0", "6_1:0"})
		must(err)
		var out []string
		for address, exists := range found {
			if exists {
				out = append(out, address)
			}
		}
		slices.Sort(out)
		return out
	}
	expect := func(what string, got, want []string) {
		t.Helper()
		if !slices.Equal(got, want) {
			t.Errorf("%s: got %v, want %v", what, got, want)
		}
	}
	for _, address := range []string{"5_1:0", "5_1:3", "55_1:0"} {
		must(device.PQ.PutPQSession(ctx, address, []byte("old")))
		must(device.PQ.PutPQSession(ctx, address, []byte(address)))
		must(device.Sessions.PutSession(ctx, address, []byte("classic")))
	}
	must(other.PQ.PutPQSession(ctx, "5_1:0", []byte("other")))
	if got, err := device.PQ.GetPQSession(ctx, "5_1:3"); err != nil || string(got) != "5_1:3" {
		t.Errorf("got session %q, %v", got, err)
	}
	if got, err := device.PQ.GetPQSession(ctx, "6_1:0"); err != nil || got != nil {
		t.Errorf("got missing session %q, %v", got, err)
	}
	expect("all", sessions(device), []string{"55_1:0", "5_1:0", "5_1:3"})
	must(device.PQ.DeletePQSession(ctx, "5_1:3"))
	expect("one deleted", sessions(device), []string{"55_1:0", "5_1:0"})
	if has, err := device.Sessions.HasSession(ctx, "5_1:3"); err != nil || !has {
		t.Errorf("the classic session was deleted too: %v", err)
	}
	must(device.Sessions.DeleteSession(ctx, "55_1:0"))
	expect("classic session deleted", sessions(device), []string{"5_1:0"})
	must(device.Sessions.DeleteAllSessions(ctx, "5_1"))
	expect("all of a user deleted", sessions(device), nil)
	expect("other account", sessions(other), []string{"5_1:0"})

	var preKeys []*pqsignal.PreKey
	for id := uint32(1); id <= 4; id++ {
		key, err := pqsignal.NewPreKey(id, device.IdentityKey, id >= 3)
		must(err)
		preKeys = append(preKeys, key)
	}
	must(device.PQ.PutKyberPreKeys(ctx, preKeys[:3]))
	time.Sleep(2 * time.Millisecond)
	must(device.PQ.PutKyberPreKeys(ctx, preKeys[3:]))
	lastResort := func() uint32 {
		t.Helper()
		key, err := device.PQ.GetLatestKyberLastResort(ctx)
		must(err)
		if key == nil {
			return 0
		}
		return key.ID
	}
	if id := lastResort(); id != 0 {
		t.Errorf("last-resort key %d wasn't uploaded yet", id)
	}
	must(device.PQ.MarkKyberPreKeysUploaded(ctx, []uint32{1, 2, 3}))
	if id := lastResort(); id != 3 {
		t.Errorf("got last-resort key %d, want 3", id)
	}
	must(device.PQ.MarkKyberPreKeysUploaded(ctx, []uint32{4}))
	if id := lastResort(); id != 4 {
		t.Errorf("got last-resort key %d, want 4", id)
	}
	if got, err := device.PQ.GetKyberPreKey(ctx, 3); err != nil || got == nil || *got != *preKeys[2] {
		t.Errorf("key 3 came back as %v, %v", got, err)
	}
	must(device.PQ.DeleteKyberPreKeys(ctx, []uint32{1}))
	must(device.PQ.DeleteOldKyberPreKeys(ctx, time.Now().Add(-time.Hour)))
	for id, want := range map[uint32]bool{1: false, 2: true, 3: true, 4: true} {
		if got, err := device.PQ.GetKyberPreKey(ctx, id); err != nil || (got != nil) != want {
			t.Errorf("key %d is %v, %v", id, got, err)
		}
	}
	if got, err := other.PQ.GetKyberPreKey(ctx, 2); err != nil || got != nil {
		t.Errorf("another account has key %v, %v", got, err)
	}
	must(device.PQ.DeleteOldKyberPreKeys(ctx, time.Now().Add(time.Hour)))
	if id := lastResort(); id != 0 {
		t.Errorf("old key %d wasn't deleted", id)
	}

	// Unlinking an account takes its keys and sessions along.
	must(other.PQ.PutKyberPreKeys(ctx, preKeys))
	must(other.Delete(ctx))
	for _, table := range []string{"whatsmeow_fork_pq_sessions", "whatsmeow_fork_kyber_pre_keys"} {
		var count int
		must(db.QueryRowContext(context.Background(), "SELECT COUNT(*) FROM "+table).Scan(&count))
		if count != 0 {
			t.Errorf("%d rows are left in %s", count, table)
		}
	}
}
