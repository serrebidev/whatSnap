module whantv-backend

go 1.27.3

require (
	github.com/Microsoft/go-winio v0.6.2
	github.com/ncruces/go-sqlite3 v0.39.0
	github.com/purpshell/meowcaller v0.0.0-20260724091720-56f599712aaa
	github.com/rs/zerolog v1.35.1
	go.mau.fi/util v0.12.0
	go.mau.fi/whatsmeow v0.0.0-20260814123134-0dcf1f50f4b1
	golang.org/x/crypto v0.62.0
	golang.org/x/image v0.47.0
	golang.org/x/sys v0.51.0
	golang.org/x/text v0.45.0
	google.golang.org/protobuf v1.36.12
)

require (
	filippo.io/edwards25519 v1.2.0 // indirect
	github.com/beeper/argo-go v1.1.2 // indirect
	github.com/coder/websocket v1.8.16 // indirect
	github.com/elliotchance/orderedmap/v3 v3.1.1 // indirect
	github.com/google/uuid v1.6.0 // indirect
	github.com/hajimehoshi/go-mp3 v0.3.4 // indirect
	github.com/kazzmir/opus-go v1.6.0 // indirect
	github.com/mattn/go-colorable v0.1.15 // indirect
	github.com/mattn/go-isatty v0.0.24 // indirect
	github.com/ncruces/go-sqlite3-wasm/v6 v6.8.35500 // indirect
	github.com/ncruces/julianday v1.0.0 // indirect
	github.com/petermattis/goid v0.0.0-20261216001037-62aa10022a66 // indirect
	github.com/pion/datachannel v1.6.2 // indirect
	github.com/pion/dtls/v3 v3.1.14 // indirect
	github.com/pion/ice/v4 v4.4.9 // indirect
	github.com/pion/logging v0.2.4 // indirect
	github.com/pion/mdns/v2 v2.2.2 // indirect
	github.com/pion/opus v0.1.0 // indirect
	github.com/pion/randutil v0.1.0 // indirect
	github.com/pion/sctp v1.11.1 // indirect
	github.com/pion/stun/v4 v4.0.1 // indirect
	github.com/pion/transport/v4 v4.1.0 // indirect
	github.com/pion/transport/v5 v5.0.1 // indirect
	github.com/pion/turn/v5 v5.1.2 // indirect
	github.com/vektah/gqlparser/v2 v2.5.36 // indirect
	github.com/wlynxg/anet v0.0.5 // indirect
	go.mau.fi/libsignal v0.2.3 // indirect
	golang.org/x/exp v0.0.0-20261214193729-c46b427933ef // indirect
	golang.org/x/net v0.65.0 // indirect
	golang.org/x/sync v0.25.0 // indirect
	golang.org/x/time v0.14.0 // indirect
	lukechampine.com/adiantum v1.1.1 // indirect
)

replace go.mau.fi/whatsmeow => github.com/aryanchoudharypro/whatsmeow v0.0.0-20261220154638-aec2aebbfbde

replace github.com/purpshell/meowcaller => github.com/aryanchoudharypro/meowcaller v0.0.0-20261218032424-1d43134c8b39

replace go.mau.fi/libsignal => ./third_party/libsignal
