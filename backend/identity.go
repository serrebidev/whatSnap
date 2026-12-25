package main

import (
	"fmt"
	"net/http"
	"strconv"
	"strings"

	"go.mau.fi/whatsmeow/proto/waCompanionReg"
	"go.mau.fi/whatsmeow/proto/waWa6"
	"go.mau.fi/whatsmeow/store"
	"google.golang.org/protobuf/proto"
)

// tools/update_wa_versions.py rewrites these two numbers.
const webClientRevision = 1060770653

const windowsAppBuild = 264801

const webViewFallbackMajor = 155

func applyClientIdentity() {
	store.SetWAVersion(store.WAVersionContainer{2, 3000, webClientRevision})
	build := strconv.Itoa(windowsAppBuild)
	agent := store.BaseClientPayload.UserAgent
	agent.AppVersion.Quaternary = proto.Uint32(windowsAppBuild)
	if len(build) == 6 {
		agent.Mcc = proto.String(build[:3])
		agent.Mnc = proto.String(build[3:])
	}

	if preferred := preferredLanguage(); preferred != "" {
		if language, country := parseLocale(preferred); language != "" {
			agent.LocaleLanguageIso6391 = proto.String(language)
			if country != "" {
				agent.LocaleCountryIso31661Alpha2 = proto.String(country)
			}
		}
	}

	store.DeviceProps.PlatformType = waCompanionReg.DeviceProps_UWP.Enum()
	store.DeviceProps.Os = proto.String("Windows")
	store.DeviceProps.Version = &waCompanionReg.DeviceProps_AppVersion{Primary: proto.Uint32(10)}

	// WIN_HYBRID is the sub-platform WhatsApp for Windows sends. It goes out
	// on every connect, so it needs no new link. Calls with it get native
	// relay blocks, which meowcaller dials over plain UDP like the real app.
	store.BaseClientPayload.WebInfo.WebSubPlatform = waWa6.ClientPayload_WebInfo_WIN_HYBRID.Enum()
}

// parseLocale splits a name like "en-GB" or "sr-Latn-RS" the way WhatsApp
// Web does for the language and country it sends at login.
func parseLocale(name string) (language, country string) {
	parts := strings.Split(name, "-")
	if !isLetters(parts[0], 2, 3) {
		return "", ""
	}
	next := 1
	if next < len(parts) && isLetters(parts[next], 4, 4) {
		next++
	}
	if next < len(parts) && (isLetters(parts[next], 2, 2) || isDigits(parts[next], 3)) {
		country = parts[next]
	}
	return parts[0], country
}

func isLetters(text string, shortest, longest int) bool {
	if len(text) < shortest || len(text) > longest {
		return false
	}
	for _, char := range text {
		if (char < 'a' || char > 'z') && (char < 'A' || char > 'Z') {
			return false
		}
	}
	return true
}

func isDigits(text string, length int) bool {
	if len(text) != length {
		return false
	}
	for _, char := range text {
		if char < '0' || char > '9' {
			return false
		}
	}
	return true
}

// webSocketHeaders adds the request headers a WebView2 page sends on the
// chat websocket upgrade and Go leaves out.
func webSocketHeaders() http.Header {
	language := "en-US"
	if preferred := preferredLanguage(); preferred != "" {
		language = preferred
	}
	acceptLanguage := language
	if base, _, found := strings.Cut(language, "-"); found {
		acceptLanguage += "," + base + ";q=0.9"
	}
	return http.Header{
		"Accept-Language": {acceptLanguage},
		"Accept-Encoding": {"gzip, deflate, br, zstd"},
	}
}

func webViewUserAgent() string {
	major := webViewFallbackMajor
	if found := installedWebViewMajor(); found > 0 {
		major = found
	}
	return fmt.Sprintf("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/%d.0.0.0 Safari/537.36 Edg/%d.0.0.0", major, major)
}

func parseWebViewMajor(version string) int {
	first, _, _ := strings.Cut(version, ".")
	major, err := strconv.Atoi(first)
	if err != nil || major < 100 {
		return 0
	}
	return major
}
