package main

import (
	"bytes"
	"image"
	"net/url"
	"os"
	"path/filepath"
	"testing"

	"go.mau.fi/whatsmeow/proto/waE2E"
)

func TestParseGiphyGIFs(t *testing.T) {
	body := []byte(`{"data":[
		{"title":"Lol GIF","alt_text":" A baby laughs. ","images":{
			"downsized_small":{"mp4":"https://media1.giphy.com/a.mp4"},
			"downsized_medium":{"url":"https://media1.giphy.com/a.gif"},
			"fixed_height_small_still":{"url":"https://media1.giphy.com/a_s.gif"}}},
		{"title":"Titled GIF","alt_text":"","images":{
			"downsized_small":{"mp4":"https://media2.giphy.com/b.mp4"},
			"downsized_medium":{"url":"https://media2.giphy.com/b.gif"}}},
		{"title":"No small video","images":{"downsized_small":{},"downsized_medium":{"url":"https://media2.giphy.com/c.gif"}}},
		{"title":"Elsewhere","images":{
			"downsized_small":{"mp4":"https://example.com/d.mp4"},
			"downsized_medium":{"url":"https://example.com/d.gif"}}}
	]}`)
	got, err := parseGiphyGIFs(body)
	if err != nil {
		t.Fatal(err)
	}
	want := []foundGIF{
		{Label: "A baby laughs.", URL: "https://media1.giphy.com/a.mp4", Still: "https://media1.giphy.com/a_s.gif"},
		{Label: "Titled GIF", URL: "https://media2.giphy.com/b.mp4"},
	}
	if len(got) != len(want) {
		t.Fatalf("got %+v, want %+v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("GIF %d = %+v, want %+v", i, got[i], want[i])
		}
	}
	if _, err := parseGiphyGIFs([]byte(`{"meta":{"status":403}}`)); err == nil {
		t.Error("a response without data should be an error")
	}
}

func TestParseKlipyGIFs(t *testing.T) {
	body := []byte(`{"result":true,"data":{"data":[
		{"type":"ad","title":"Buy this"},
		{"type":"gif","title":"Small","file":{
			"sm":{"mp4":{"url":"https://static.klipy.com/s.mp4","size":100},"gif":{"url":"https://static.klipy.com/s.gif","size":5}},
			"md":{"mp4":{"url":"https://static.klipy.com/m.mp4","size":200}}}},
		{"type":"gif","title":"Smaller medium","file":{
			"sm":{"mp4":{"url":"https://static.klipy.com/s2.mp4","size":300}},
			"md":{"mp4":{"url":"https://static.klipy.com/m2.mp4","size":200}}}},
		{"type":"gif","title":"Only HD, too big","file":{"hd":{"mp4":{"url":"https://static.klipy.com/h.mp4","size":2000000}}}},
		{"type":"gif","title":"Only tiny","file":{"xs":{"mp4":{"url":"https://static.klipy.com/x.mp4","size":10}}}}
	]}}`)
	got, err := parseKlipyGIFs(body)
	if err != nil {
		t.Fatal(err)
	}
	want := []foundGIF{
		{Label: "Small", URL: "https://static.klipy.com/s.mp4", Still: "https://static.klipy.com/s.gif"},
		{Label: "Smaller medium", URL: "https://static.klipy.com/m2.mp4"},
		{Label: "Only tiny", URL: "https://static.klipy.com/x.mp4"},
	}
	if len(got) != len(want) {
		t.Fatalf("got %+v, want %+v", got, want)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("GIF %d = %+v, want %+v", i, got[i], want[i])
		}
	}
	if _, err := parseKlipyGIFs([]byte(`{"result":false}`)); err == nil {
		t.Error("a failed response should be an error")
	}
}

func TestGIFSearchURLs(t *testing.T) {
	parse := func(raw string) (string, url.Values) {
		u, err := url.Parse(raw)
		if err != nil {
			t.Fatal(err)
		}
		return u.Path, u.Query()
	}
	path, q := parse(giphySearchURL("", "fr"))
	if path != "/v1/gifs/trending" || q.Has("q") || q.Has("lang") || q.Get("rating") != "pg-13" || q.Get("limit") != "100" {
		t.Errorf("Giphy trending: %s %v", path, q)
	}
	path, q = parse(giphySearchURL("cats & dogs", "fr"))
	if path != "/v1/gifs/search" || q.Get("q") != "cats & dogs" || q.Get("lang") != "fr" {
		t.Errorf("Giphy search: %s %v", path, q)
	}
	path, q = parse(klipySearchURL("", ""))
	if path != "/api/v1/"+klipyKey+"/gifs/trending" || q.Has("q") || q.Has("locale") {
		t.Errorf("Klipy trending: %s %v", path, q)
	}
	path, q = parse(klipySearchURL("HAHA", "id"))
	if path != "/api/v1/"+klipyKey+"/gifs/search" || q.Get("q") != "HAHA" || q.Get("locale") != "id" || q.Get("content_filter") != "low" {
		t.Errorf("Klipy search: %s %v", path, q)
	}
}

func TestGIFMediaURLAllowed(t *testing.T) {
	for raw, want := range map[string]bool{
		"https://media3.giphy.com/media/x/giphy.mp4": true,
		"https://static.klipy.com/ii/a.mp4":          true,
		"http://media3.giphy.com/a.mp4":              false,
		"https://media3.giphy.com.example.com/a.mp4": false,
		"https://user@media3.giphy.com/a.mp4":        false,
		"https://media3.giphy.com:8443/a.mp4":        false,
		"https://127.0.0.1/a.mp4":                    false,
		"file:///C:/a.mp4":                           false,
		"":                                           false,
	} {
		if got := gifMediaURLAllowed(raw); got != want {
			t.Errorf("gifMediaURLAllowed(%q) = %v, want %v", raw, got, want)
		}
	}
}

func TestGIFSurvivesRetry(t *testing.T) {
	for _, c := range []struct {
		gif            outgoingGIF
		filename, text string
	}{
		{outgoingGIF{label: "A baby laughs: twice", attribution: waE2E.VideoMessage_GIPHY}, "giphy.mp4", "[Video] GIF: A baby laughs: twice"},
		{outgoingGIF{attribution: waE2E.VideoMessage_KLIPY}, "klipy.mp4", "[Video] GIF"},
	} {
		if got := c.gif.displayText(); got != c.text {
			t.Errorf("displayText = %q, want %q", got, c.text)
		}
		if gif := retriedGIF("video", c.filename, c.text); gif == nil || *gif != c.gif {
			t.Errorf("retriedGIF(%q) = %+v, want %+v", c.text, gif, c.gif)
		}
	}
	// A GIF file goes as a video with its caption, and stays a GIF.
	if gif := retriedGIF("video", "cat.GIF", "[Video] look"); gif == nil || *gif != (outgoingGIF{}) || gif.displayText() != "" {
		t.Errorf("a GIF file was retried as %+v", gif)
	}
	for _, c := range [][3]string{
		{"video", "a.mp4", "[Video]"}, {"video", "a.mp4", "[Video] GIF: a caption"},
		{"video", "giphy.mp4", "[Video] a caption"}, {"image", "cat.gif", "[Image]"},
	} {
		if gif := retriedGIF(c[0], c[1], c[2]); gif != nil {
			t.Errorf("%v isn't a GIF", c)
		}
	}
}

func TestOutgoingGIFMessage(t *testing.T) {
	var msg waE2E.VideoMessage
	newOutgoingGIF("klipy", " A cat ").apply(&msg)
	if !msg.GetGifPlayback() || msg.GetGifAttribution() != waE2E.VideoMessage_KLIPY || msg.GetAccessibilityLabel() != "A cat" {
		t.Errorf("unexpected message %v", &msg)
	}
	var plain waE2E.VideoMessage
	(*outgoingGIF)(nil).apply(&plain)
	if plain.GifPlayback != nil || plain.GifAttribution != nil {
		t.Errorf("a plain video became a GIF: %v", &plain)
	}
}

// TestLiveGIFSearch asks the real providers, to check the keys still work:
// WHATSNAP_LIVE_GIFS=1 go test -run TestLiveGIFSearch
func TestLiveGIFSearch(t *testing.T) {
	if os.Getenv("WHATSNAP_LIVE_GIFS") == "" {
		t.Skip("set WHATSNAP_LIVE_GIFS to ask the real providers")
	}
	for _, provider := range []string{giphyProvider, klipyProvider} {
		for _, query := range []string{"", "HAHA", "SAD", "LOVE", "REACTIONS", "SPORTS", "TV", "happy birthday"} {
			t.Run(provider+"/"+query, func(t *testing.T) {
				t.Parallel()
				gifs, err := searchGIFs(t.Context(), provider, query, "en")
				if err != nil || len(gifs) == 0 {
					t.Fatalf("%d GIFs, %v", len(gifs), err)
				}
				unnamed, noStill := 0, 0
				for _, gif := range gifs {
					if gif.Label == "" {
						unnamed++
					}
					if gif.Still == "" {
						noStill++
					}
				}
				video, err := gifGet(t.Context(), gifMediaClient, gifs[0].URL, gifDownloadMaxBytes)
				if err != nil {
					t.Fatal(err)
				}
				path := filepath.Join(t.TempDir(), "a.mp4")
				if err := os.WriteFile(path, video, 0o600); err != nil {
					t.Fatal(err)
				}
				info, err := readVideoInfo(path)
				if err != nil {
					t.Fatal(err)
				}
				still, err := gifGet(t.Context(), gifMediaClient, gifs[0].Still, gifStillMaxBytes)
				if err != nil {
					t.Fatal(err)
				}
				if _, _, err := image.Decode(bytes.NewReader(still)); err != nil {
					t.Fatal(err)
				}
				t.Logf("%d GIFs, %d unnamed, %d without a still; first %q, %d bytes, %+v", len(gifs), unnamed, noStill, gifs[0].Label, len(video), *info)
			})
		}
	}
}
