#!/usr/bin/env bash
# e2e regression: `model` field validation + response_format matrix (DO-874).
#
# Runs against any live tinyasr-server instance (local build, CT131 instance
# port, or the GPUStack gateway). Needs one Chinese speech WAV (16 kHz mono
# preferred, e.g. a FLEURS cmn_hans_cn clip).
#
# Usage:
#   ./model-validation.sh <base-url> <wav-file> [expected-text-substring]
#
# Examples:
#   ./model-validation.sh http://127.0.0.1:18099 po-zh.wav 开放时间
#   ./model-validation.sh http://192.168.144.131:40003 po-zh.wav 开放时间
#
# Exit code: 0 = all checks passed, 1 = at least one check failed.

set -u

BASE="${1:?usage: $0 <base-url> <wav-file> [expected-text-substring]}"
WAV="${2:?missing wav file}"
EXPECT="${3:-}"

[ -f "$WAV" ] || { echo "wav file not found: $WAV" >&2; exit 2; }

PASS=0
FAIL=0

# check <name> <expected-substring-or-code> <actual> <mode:code|body|!body>
check() {
    local name="$1" want="$2" got="$3" mode="$4"
    local ok=1
    case "$mode" in
        code)  [ "$got" = "$want" ] && ok=0 ;;
        body)  case "$got" in *"$want"*) ok=0 ;; esac ;;
        !body) case "$got" in *"$want"*) ;; *) ok=0 ;; esac ;;
    esac
    if [ "$ok" -eq 0 ]; then
        PASS=$((PASS + 1)); echo "PASS  $name"
    else
        FAIL=$((FAIL + 1)); echo "FAIL  $name (want[$mode]=$want got=$got)"
    fi
}

REQ_CODE=""; REQ_BODY=""
req() { # req <curl-args...>; result in $REQ_CODE / $REQ_BODY
    local tmp; tmp=$(mktemp)
    REQ_CODE=$(curl -s -o "$tmp" -w '%{http_code}' -X POST \
        "$BASE/v1/audio/transcriptions" "$@")
    REQ_BODY=$(cat "$tmp")
    rm -f "$tmp"
}

echo "== target: $BASE  wav: $WAV =="

req -F model=nonexistent -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'unknown model -> 404' 404 "$code" code
check 'unknown model -> code=model_not_found' '"code":"model_not_found"' "$body" body
check 'unknown model -> type=invalid_request_error' '"type":"invalid_request_error"' "$body" body
check 'unknown model -> param=model' '"param":"model"' "$body" body

req -F model=tinyasr-server -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'near-miss model name -> 404' 404 "$code" code

req -F model=TINYASR -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'model is case-sensitive -> 404' 404 "$code" code

req -F model=tinyasr -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'model=tinyasr -> 200' 200 "$code" code
[ -n "$EXPECT" ] && check 'model=tinyasr -> transcript contains expected text' "$EXPECT" "$body" body

req -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'model omitted -> 200 (service-name fallback)' 200 "$code" code

req -F model= -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'model empty -> 200 (service-name fallback)' 200 "$code" code

req -F 'model= tinyasr ' -F language=zh -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'model with surrounding whitespace -> 200 (trimmed)' 200 "$code" code

req -F model=nonexistent; code=$REQ_CODE; body=$REQ_BODY
check 'missing file takes precedence over unknown model -> 400' 400 "$code" code

for fmt in json text verbose_json; do
    req -F model=tinyasr -F language=zh -F response_format=$fmt -F file=@"$WAV"
    code=$REQ_CODE; body=$REQ_BODY
    check "response_format=$fmt -> 200" 200 "$code" code
    case "$fmt" in
        json)         check 'json body has .text' '"text"' "$body" body ;;
        text)         check 'text body has no json wrapper' '"text"' "$body" '!body' ;;
        verbose_json) check 'verbose_json body has segments' '"segments"' "$body" body ;;
    esac
done

req -F model=tinyasr -F file=@"$WAV"; code=$REQ_CODE; body=$REQ_BODY
check 'language omitted (auto-detect) -> 200' 200 "$code" code

echo "== result: $PASS passed, $FAIL failed =="
[ "$FAIL" -eq 0 ]
