package main

import (
	"context"
	"path/filepath"
	"sync"
	"testing"
	"time"
)

// Exercise the production pool and transaction settings. A pool with several
// connections is not by itself a locking failure: busy_timeout serializes
// competing immediate write transactions while WAL allows concurrent readers.
func TestSQLiteConcurrentImmediateWrites(t *testing.T) {
	db, err := openSQLite(filepath.Join(t.TempDir(), "contention.db"), nil)
	if err != nil {
		t.Fatal(err)
	}
	defer db.Close()
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	if _, err := db.ExecContext(ctx, "CREATE TABLE counter (value INTEGER); INSERT INTO counter VALUES (0)"); err != nil {
		t.Fatal(err)
	}
	const workers, writes = 8, 30
	start := make(chan struct{})
	var wg sync.WaitGroup
	for range workers {
		wg.Go(func() {
			<-start
			for range writes {
				tx, err := db.BeginTx(ctx, nil)
				if err != nil {
					t.Error(err)
					return
				}
				var value int
				if err = tx.QueryRowContext(ctx, "SELECT value FROM counter").Scan(&value); err == nil {
					_, err = tx.ExecContext(ctx, "UPDATE counter SET value = ?", value+1)
				}
				if err != nil {
					tx.Rollback()
					t.Error(err)
					return
				}
				if err = tx.Commit(); err != nil {
					t.Error(err)
					return
				}
			}
		})
	}
	close(start)
	wg.Wait()
	var got int
	if err := db.QueryRowContext(ctx, "SELECT value FROM counter").Scan(&got); err != nil {
		t.Fatal(err)
	}
	if got != workers*writes {
		t.Fatalf("lost writes: got %d, want %d", got, workers*writes)
	}
}
