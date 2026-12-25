package main

import (
	"context"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"net"
	"net/http"
	"net/url"
	"os"
	"regexp"
	"slices"
	"strings"
	"time"

	"go.mau.fi/whatsmeow/proto/waE2E"
	"google.golang.org/protobuf/proto"
)

// GIF search asks GIPHY or Klipy directly, as WA Web does, with the keys WA
// Web carries in its own code (WAWebGifPanelGifInfo, WAWebKlipyAppKey).
// Nothing sends new ones: if a provider stops accepting its key, take the
// current one from those modules.
const (
	giphyKey = "SPCZpy9mSOFVRbCLsuM5xWGUgcefkuCn"
	klipyKey = "TMGoq5VsxtbXRRcFK9XABHkpqycFDouiV9mFWonaMYM4S6BnZmbvJBaZBvip0xqq"

	giphyProvider = "giphy"
	klipyProvider = "klipy"

	// gifProviderKlipy is the gif_provider flag's value for Klipy; every
	// other value is GIPHY (WAWebGifProvider).
	gifProviderKlipy = 3

	gifSearchTimeout    = 20 * time.Second
	gifSearchMaxBytes   = 16 << 20
	gifDownloadMaxBytes = 16 << 20
	gifStillMaxBytes    = 4 << 20
	// klipyBigVideo is the size over which WA Web looks for a smaller file.
	klipyBigVideo = 1 << 20
)

var (
	gifMediaHosts = []string{
		"media.giphy.com", "media0.giphy.com", "media1.giphy.com", "media2.giphy.com", "media3.giphy.com",
		"media4.giphy.com", "i.giphy.com", "static.klipy.com", "static1.klipy.com", "static2.klipy.com",
	}
	gifLanguage = regexp.MustCompile(`^[a-z]{2}$`)

	gifSearchClient = &http.Client{Timeout: gifSearchTimeout}
	gifMediaClient  = &http.Client{
		Timeout: 60 * time.Second,
		CheckRedirect: func(req *http.Request, via []*http.Request) error {
			if len(via) > 5 || !gifMediaURLAllowed(req.URL.String()) {
				return errors.New("redirected away from the GIF provider")
			}
			return nil
		},
	}
)

type foundGIF struct {
	Label string `json:"label"`
	URL   string `json:"url"`
	// Still is a GIF whose first frame becomes the message's preview.
	Still string `json:"still"`
}

func gifMediaURLAllowed(raw string) bool {
	u, err := url.Parse(raw)
	return err == nil && u.Scheme == "https" && u.User == nil && slices.Contains(gifMediaHosts, u.Host)
}

func allowedGIFURLOrEmpty(raw string) string {
	if gifMediaURLAllowed(raw) {
		return raw
	}
	return ""
}

func giphySearchURL(query, lang string) string {
	q := url.Values{"api_key": {giphyKey}, "limit": {"100"}, "rating": {"pg-13"}}
	kind := "trending"
	if query != "" {
		kind = "search"
		q.Set("q", query)
		q.Set("lang", lang)
	}
	return "https://api.giphy.com/v1/gifs/" + kind + "?" + q.Encode()
}

func klipySearchURL(query, lang string) string {
	q := url.Values{"page": {"1"}, "per_page": {"100"}, "content_filter": {"low"}, "format_filter": {"mp4,gif,webp"}}
	if lang != "" {
		q.Set("locale", lang)
	}
	kind := "trending"
	if query != "" {
		kind = "search"
		q.Set("q", query)
	}
	return "https://api.klipy.com/api/v1/" + klipyKey + "/gifs/" + kind + "?" + q.Encode()
}

// parseGiphyGIFs keeps the GIFs WA Web would show: those with a small video.
func parseGiphyGIFs(body []byte) ([]foundGIF, error) {
	type image struct {
		URL string `json:"url"`
		MP4 string `json:"mp4"`
	}
	var resp struct {
		Data []struct {
			Title   string `json:"title"`
			AltText string `json:"alt_text"`
			Images  struct {
				DownsizedSmall  image `json:"downsized_small"`
				DownsizedMedium image `json:"downsized_medium"`
				Still           image `json:"fixed_height_small_still"`
			} `json:"images"`
		} `json:"data"`
	}
	if err := json.Unmarshal(body, &resp); err != nil {
		return nil, err
	}
	if resp.Data == nil {
		return nil, errors.New("unexpected GIPHY response")
	}
	gifs := []foundGIF{}
	for _, item := range resp.Data {
		if !gifMediaURLAllowed(item.Images.DownsizedSmall.MP4) || item.Images.DownsizedMedium.URL == "" {
			continue
		}
		label := strings.TrimSpace(item.AltText)
		if label == "" {
			label = strings.TrimSpace(item.Title)
		}
		gifs = append(gifs, foundGIF{
			Label: label, URL: item.Images.DownsizedSmall.MP4, Still: allowedGIFURLOrEmpty(item.Images.Still.URL),
		})
	}
	return gifs, nil
}

type klipyMedia struct {
	URL  string `json:"url"`
	Size int64  `json:"size"`
}

type klipySize struct {
	MP4 *klipyMedia `json:"mp4"`
	GIF *klipyMedia `json:"gif"`
}

// video returns the size's video, nil when it has none.
func (s klipySize) video() *klipyMedia {
	if s.MP4 == nil || s.MP4.URL == "" {
		return nil
	}
	return s.MP4
}

type klipyFile struct {
	HD klipySize `json:"hd"`
	MD klipySize `json:"md"`
	SM klipySize `json:"sm"`
	XS klipySize `json:"xs"`
}

// bestVideo picks the video WA Web sends (WAWebGifPanelKlipySearch): the
// small one, unless the medium one is a smaller file.
func (f klipyFile) bestVideo() *klipyMedia {
	fits := func(m *klipyMedia) bool { return m != nil && m.Size > 0 && m.Size <= klipyBigVideo }
	small, medium := f.SM.video(), f.MD.video()
	if small != nil {
		if fits(medium) && small.Size > medium.Size {
			return medium
		}
		return small
	}
	for _, m := range []*klipyMedia{medium, f.HD.video(), f.XS.video()} {
		if fits(m) {
			return m
		}
	}
	return nil
}

func parseKlipyGIFs(body []byte) ([]foundGIF, error) {
	var resp struct {
		Result bool `json:"result"`
		Data   struct {
			Data []struct {
				Type  string    `json:"type"`
				Title string    `json:"title"`
				File  klipyFile `json:"file"`
			} `json:"data"`
		} `json:"data"`
	}
	if err := json.Unmarshal(body, &resp); err != nil {
		return nil, err
	}
	if !resp.Result || resp.Data.Data == nil {
		return nil, errors.New("unexpected Klipy response")
	}
	gifs := []foundGIF{}
	for _, item := range resp.Data.Data {
		video := item.File.bestVideo()
		if item.Type == "ad" || video == nil || !gifMediaURLAllowed(video.URL) {
			continue
		}
		still := ""
		for _, size := range []klipySize{item.File.XS, item.File.SM} {
			if still == "" && size.GIF != nil {
				still = allowedGIFURLOrEmpty(size.GIF.URL)
			}
		}
		gifs = append(gifs, foundGIF{Label: strings.TrimSpace(item.Title), URL: video.URL, Still: still})
	}
	return gifs, nil
}

func gifGet(ctx context.Context, client *http.Client, rawURL string, limit int64) ([]byte, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, rawURL, nil)
	if err != nil {
		return nil, errors.New("bad GIF address")
	}
	resp, err := client.Do(req)
	if err != nil {
		// The address in a url.Error has the key and the search in it, which
		// don't belong in the log.
		var urlErr *url.Error
		if errors.As(err, &urlErr) {
			err = urlErr.Err
		}
		return nil, err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("HTTP %d", resp.StatusCode)
	}
	data, err := io.ReadAll(io.LimitReader(resp.Body, limit+1))
	if err != nil {
		return nil, err
	}
	if int64(len(data)) > limit {
		return nil, errors.New("the file is too large")
	}
	return data, nil
}

func searchGIFs(ctx context.Context, provider, query, lang string) ([]foundGIF, error) {
	searchURL, parse := giphySearchURL(query, lang), parseGiphyGIFs
	if provider == klipyProvider {
		searchURL, parse = klipySearchURL(query, lang), parseKlipyGIFs
	}
	body, err := gifGet(ctx, gifSearchClient, searchURL, gifSearchMaxBytes)
	if err != nil {
		return nil, err
	}
	return parse(body)
}

// handleSearchGIFs answers with the GIFs for a search, or the trending ones
// for an empty search. "query" comes back so the panel can tell whether the
// answer is still the one it wants.
func (acc *Account) handleSearchGIFs(conn net.Conn, raw json.RawMessage) {
	var data struct {
		Query string `json:"query"`
		Lang  string `json:"lang"`
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	lang := data.Lang
	if !gifLanguage.MatchString(lang) {
		lang = ""
	}
	providers := []string{giphyProvider}
	if acc.serverFlagInt(flagGIFProvider, 0) == gifProviderKlipy {
		providers = []string{klipyProvider, giphyProvider}
	}
	for _, provider := range providers {
		gifs, err := searchGIFs(context.Background(), provider, strings.TrimSpace(data.Query), lang)
		if err != nil {
			log.Printf("GIF search on %s failed: %v", provider, err)
			continue
		}
		acc.sendEvent(conn, "gifs", map[string]interface{}{"query": data.Query, "provider": provider, "gifs": gifs})
		return
	}
	acc.sendEvent(conn, "gifs", map[string]interface{}{"query": data.Query, "failed": true})
}

// handleSendGIF downloads a GIF found by handleSearchGIFs and sends it like
// an attached one, marked as coming from its provider.
func (acc *Account) handleSendGIF(conn net.Conn, raw json.RawMessage) {
	var data struct {
		JID         string `json:"jid"`
		Provider    string `json:"provider"`
		ReplyToID   string `json:"reply_to_id"`
		ReplySender string `json:"reply_to_sender"`
		foundGIF
	}
	if err := json.Unmarshal(raw, &data); err != nil {
		return
	}
	fail := func(err error) {
		log.Printf("Couldn't send a GIF from %s: %v", data.Provider, err)
		acc.sendEvent(conn, "error", map[string]string{"message": "Couldn't send the GIF."})
	}
	if !gifMediaURLAllowed(data.URL) || (data.Provider != giphyProvider && data.Provider != klipyProvider) {
		fail(errors.New("not a GIF provider's address"))
		return
	}
	ctx := context.Background()
	video, err := gifGet(ctx, gifMediaClient, data.URL, gifDownloadMaxBytes)
	if err != nil {
		fail(err)
		return
	}
	file, err := os.CreateTemp("", "whatsnap-gif-*.mp4")
	if err != nil {
		fail(err)
		return
	}
	_, err = file.Write(video)
	if closeErr := file.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		os.Remove(file.Name())
		fail(err)
		return
	}
	thumbnail := ""
	if gifMediaURLAllowed(data.Still) {
		if still, err := gifGet(ctx, gifMediaClient, data.Still, gifStillMaxBytes); err == nil {
			thumbnail = base64.StdEncoding.EncodeToString(still)
		}
	}
	attachment, err := json.Marshal(SendAttachmentData{
		JID: data.JID, Type: "video", Path: file.Name(), Mimetype: "video/mp4", Filename: data.Provider + ".mp4",
		Thumbnail: thumbnail, GifPlayback: true, GifLabel: data.Label, GifProvider: data.Provider,
		ReplyToID: data.ReplyToID, ReplySender: data.ReplySender,
	})
	if err != nil {
		os.Remove(file.Name())
		fail(err)
		return
	}
	acc.handleSendAttachment(conn, attachment)
}

// outgoingGIF is what a video sent as a GIF says about itself. One attached
// from a file has neither a label nor a provider.
type outgoingGIF struct {
	label       string
	attribution waE2E.VideoMessage_Attribution
}

func newOutgoingGIF(provider, label string) *outgoingGIF {
	gif := &outgoingGIF{label: strings.TrimSpace(label)}
	switch provider {
	case giphyProvider:
		gif.attribution = waE2E.VideoMessage_GIPHY
	case klipyProvider:
		gif.attribution = waE2E.VideoMessage_KLIPY
	}
	return gif
}

// displayText is a provider's GIF as the message list shows it, "" for a GIF
// from a file, which reads as a video with its caption.
func (gif *outgoingGIF) displayText() string {
	if gif == nil || gif.attribution == waE2E.VideoMessage_NONE {
		return ""
	}
	return videoText(&waE2E.VideoMessage{GifPlayback: proto.Bool(true), AccessibilityLabel: proto.String(gif.label)})
}

func (gif *outgoingGIF) apply(video *waE2E.VideoMessage) {
	if gif == nil {
		return
	}
	video.GifPlayback = proto.Bool(true)
	video.GifAttribution = gif.attribution.Enum()
	if gif.label != "" {
		video.AccessibilityLabel = proto.String(gif.label)
	}
}

// retriedGIF tells from a failed message's row whether it was going as a GIF,
// nil when it wasn't.
func retriedGIF(mediaType, filename, text string) *outgoingGIF {
	if mediaType != "video" {
		return nil
	}
	if strings.HasSuffix(strings.ToLower(filename), ".gif") {
		return &outgoingGIF{}
	}
	provider, isMP4 := strings.CutSuffix(filename, ".mp4")
	label, isGIF := strings.CutPrefix(text, "[Video] GIF")
	if !isMP4 || !isGIF || (provider != giphyProvider && provider != klipyProvider) {
		return nil
	}
	return newOutgoingGIF(provider, strings.TrimPrefix(label, ": "))
}
