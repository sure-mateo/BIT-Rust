<?php
require_once __DIR__ . '/config.php';

$token = $_GET['token'] ?? '';
if (empty($token)) { http_response_code(403); die('Access denied'); }

$result = validateToken($token);
if (!$result) { http_response_code(403); die('Invalid token'); }

$channel = getChannelById($result['id']);
if (!$channel) { http_response_code(404); die('Not found'); }

$streamUrl = getStreamUrl($channel, $result['stream']);
if (empty($streamUrl)) { http_response_code(404); die('Stream not found'); }

function isPublicMediaHost($host) {
    $host = strtolower(rtrim(trim($host, '[]'), '.'));
    if ($host === 'localhost' || substr($host, -10) === '.localhost' || substr($host, -6) === '.local' || substr($host, -9) === '.internal') return false;
    if (filter_var($host, FILTER_VALIDATE_IP)) {
        return filter_var($host, FILTER_VALIDATE_IP, FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE) !== false;
    }
    return true;
}

$rootParts = parse_url($streamUrl);
if (!$rootParts || !in_array(strtolower($rootParts['scheme'] ?? ''), ['http', 'https'], true) || empty($rootParts['host']) || !isPublicMediaHost($rootParts['host'])) {
    http_response_code(502);
    die('Invalid stream host');
}

$directUrl = $_GET['url'] ?? '';
$directSignature = $_GET['sig'] ?? '';

if ($directUrl !== '') {
    $expectedSignature = hash_hmac('sha256', $token . '|' . $directUrl, ENCRYPT_KEY);
    if (!is_string($directSignature) || !hash_equals($expectedSignature, $directSignature)) {
        http_response_code(403);
        die('Invalid proxy signature');
    }
    $parts = parse_url($directUrl);
    if (!$parts || !in_array(strtolower($parts['scheme'] ?? ''), ['http', 'https'], true) || empty($parts['host']) || !isPublicMediaHost($parts['host']) || isset($parts['user']) || isset($parts['pass'])) {
        http_response_code(400);
        die('Invalid media URL');
    }
}

// Channel-specific headers
$channelUA = $channel['user_agent'] ?? '';
$channelRef = $channel['referer'] ?? '';
$channelOrigin = $channel['origin'] ?? '';

function requestedByteRange() {
    $range = trim((string)($_SERVER['HTTP_RANGE'] ?? ''));
    return preg_match('/^bytes=(?:\d+-\d*|-\d+)(?:,(?:\d+-\d*|-\d+))*$/i', $range) ? $range : '';
}

function fetchUrl($url, $ua = '', $ref = '', $forwardRange = false) {
    $headers = [];
    $responseHeaders = [];
    $parsed = parse_url($url);
    $defaultRef = ($parsed['scheme'] ?? 'https') . '://' . ($parsed['host'] ?? '');
    $useRef = $ref ?: $defaultRef;
    $useUA = $ua ?: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36';

    $ch = curl_init();
    $requestHeaders = [
        'Referer: ' . $useRef,
        'Origin: ' . ($parsed['scheme'] ?? 'https') . '://' . ($parsed['host'] ?? ''),
    ];
    $byteRange = $forwardRange ? requestedByteRange() : '';
    if ($byteRange !== '') {
        $requestHeaders[] = 'Range: ' . $byteRange;
    }
    curl_setopt_array($ch, [
        CURLOPT_URL => $url,
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_FOLLOWLOCATION => true,
        CURLOPT_SSL_VERIFYPEER => true,
        CURLOPT_SSL_VERIFYHOST => 2,
        CURLOPT_TIMEOUT => 30,
        CURLOPT_USERAGENT => $useUA,
        CURLOPT_PROTOCOLS => CURLPROTO_HTTP | CURLPROTO_HTTPS,
        CURLOPT_REDIR_PROTOCOLS => CURLPROTO_HTTP | CURLPROTO_HTTPS,
        CURLOPT_HTTPHEADER => $requestHeaders,
        CURLOPT_HEADERFUNCTION => function ($curl, $headerLine) use (&$responseHeaders) {
            if (preg_match('/^(Content-Range|Accept-Ranges|Last-Modified|ETag):\s*(.+)$/i', trim($headerLine), $match)) {
                $responseHeaders[strtolower($match[1])] = trim($match[2]);
            }
            return strlen($headerLine);
        },
    ]);
    $content = curl_exec($ch);
    $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
    $contentType = curl_getinfo($ch, CURLINFO_CONTENT_TYPE);
    curl_close($ch);
    return [$content, $httpCode, $contentType, $responseHeaders];
}

function resolveMediaUrl($baseUrl, $reference) {
    $reference = trim($reference);
    if (preg_match('#^https?://#i', $reference)) return $reference;
    $base = parse_url($baseUrl);
    if (!$base || empty($base['scheme']) || empty($base['host'])) return $reference;
    $origin = strtolower($base['scheme']) . '://' . $base['host'];
    if (isset($base['port'])) $origin .= ':' . $base['port'];
    if (strpos($reference, '//') === 0) return $base['scheme'] . ':' . $reference;

    $ref = parse_url($reference);
    $refPath = $ref['path'] ?? '';
    if ($refPath === '') {
        $path = $base['path'] ?? '/';
        $query = array_key_exists('query', $ref) ? '?' . $ref['query'] : (isset($base['query']) ? '?' . $base['query'] : '');
    } else {
        $path = (strpos($refPath, '/') === 0)
            ? $refPath
            : rtrim(dirname($base['path'] ?? '/'), '/') . '/' . $refPath;
        $segments = [];
        foreach (explode('/', $path) as $segment) {
            if ($segment === '' || $segment === '.') continue;
            if ($segment === '..') { array_pop($segments); continue; }
            $segments[] = $segment;
        }
        $path = '/' . implode('/', $segments);
        $query = isset($ref['query']) ? '?' . $ref['query'] : '';
    }
    $fragment = isset($ref['fragment']) ? '#' . $ref['fragment'] : '';
    return $origin . $path . $query . $fragment;
}

function signedProxyUrl($url, $token) {
    $signature = hash_hmac('sha256', $token . '|' . $url, ENCRYPT_KEY);
    return 'proxy.php?token=' . rawurlencode($token) . '&url=' . rawurlencode($url) . '&sig=' . rawurlencode($signature);
}

function rewriteM3u8($content, $baseUrl, $result) {
    $newToken = generateToken($result['id'], $result['stream']);
    $lines = explode("\n", $content);
    $out = '';
    foreach ($lines as $line) {
        $trimmed = trim($line);
        if (empty($trimmed)) { $out .= "\n"; continue; }
        if (strpos($trimmed, '#') === 0) {
            $rewritten = preg_replace_callback('/URI=("([^"]+)"|([^,\s]+))/i', function ($match) use ($baseUrl, $newToken) {
                $reference = !empty($match[2]) ? $match[2] : ($match[3] ?? '');
                if (preg_match('#^(data:|skd:)#i', $reference)) return $match[0];
                $resolved = resolveMediaUrl($baseUrl, $reference);
                return 'URI="' . signedProxyUrl($resolved, $newToken) . '"';
            }, $line);
            $out .= $rewritten . "\n";
            continue;
        }
        $resolved = resolveMediaUrl($baseUrl, $trimmed);
        $out .= signedProxyUrl($resolved, $newToken) . "\n";
    }
    return $out;
}

// === Handle sub-requests (segments, sub-playlists) ===
if (!empty($directUrl)) {
    list($content, $httpCode, $contentType, $upstreamHeaders) = fetchUrl($directUrl, $channelUA, $channelRef, true);
    if ($httpCode >= 400 || $content === false) {
        http_response_code($httpCode === 416 ? 416 : 502);
        exit;
    }

    // If this is an m3u8 playlist, rewrite URLs inside it
    if (preg_match('/\.m3u8/i', $directUrl) || preg_match('/application\/(vnd\.apple\.mpegurl|x-mpegurl)/i', $contentType)) {
        header('Content-Type: application/vnd.apple.mpegurl; charset=utf-8');
        header('Access-Control-Allow-Origin: *');
        header('Cache-Control: no-cache');
        echo rewriteM3u8($content, $directUrl, $result);
        exit;
    }

    // Non-m3u8 content (TS segments, etc.) — pass through
    if ($httpCode === 206) http_response_code(206);
    if ($contentType) header('Content-Type: ' . $contentType);
    else header('Content-Type: application/octet-stream');
    foreach (['content-range' => 'Content-Range', 'accept-ranges' => 'Accept-Ranges', 'last-modified' => 'Last-Modified', 'etag' => 'ETag'] as $headerKey => $headerName) {
        if (isset($upstreamHeaders[$headerKey]) && strpos($upstreamHeaders[$headerKey], "\r") === false && strpos($upstreamHeaders[$headerKey], "\n") === false) {
            header($headerName . ': ' . $upstreamHeaders[$headerKey]);
        }
    }
    header('Access-Control-Allow-Origin: *');
    header('Cache-Control: no-cache');
    echo $content;
    exit;
}

// === Handle main stream request ===
$isM3u8 = preg_match('/\.m3u8/i', $streamUrl);
if (!$isM3u8) {
    // Non-HLS stream — stream directly through proxy
    header('Access-Control-Allow-Origin: *');
    header('Cache-Control: no-cache');
    $upstreamHeaders = [];
    if ($channelRef) $upstreamHeaders[] = 'Referer: ' . $channelRef;
    $byteRange = requestedByteRange();
    if ($byteRange !== '') $upstreamHeaders[] = 'Range: ' . $byteRange;
    $ch = curl_init();
    $curlOpts = [
        CURLOPT_URL => $streamUrl,
        CURLOPT_FOLLOWLOCATION => true,
        CURLOPT_SSL_VERIFYPEER => true,
        CURLOPT_SSL_VERIFYHOST => 2,
        CURLOPT_TIMEOUT => 0,
        CURLOPT_FILE => fopen('php://output', 'w'),
        CURLOPT_USERAGENT => $channelUA ?: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36',
        CURLOPT_PROTOCOLS => CURLPROTO_HTTP | CURLPROTO_HTTPS,
        CURLOPT_REDIR_PROTOCOLS => CURLPROTO_HTTP | CURLPROTO_HTTPS,
        CURLOPT_HEADERFUNCTION => function ($curl, $headerLine) {
            $length = strlen($headerLine);
            if (preg_match('#^HTTP/\\S+\\s+(\\d{3})#i', $headerLine, $status)) {
                $statusCode = (int)$status[1];
                http_response_code($statusCode === 416 ? 416 : ($statusCode >= 400 ? 502 : $statusCode));
            }
            if (preg_match('/^(Content-Type|Content-Length|Content-Range|Accept-Ranges|Last-Modified|ETag):\\s*(.+)$/i', trim($headerLine), $header)) {
                $name = strtolower($header[1]);
                $safeHeaders = ['content-type', 'content-length', 'content-range', 'accept-ranges', 'last-modified', 'etag'];
                if (in_array($name, $safeHeaders, true) && strpos($header[2], "\r") === false && strpos($header[2], "\n") === false) {
                    header($header[1] . ': ' . $header[2]);
                }
            }
            return $length;
        },
    ];
    if ($upstreamHeaders) $curlOpts[CURLOPT_HTTPHEADER] = $upstreamHeaders;
    curl_setopt_array($ch, $curlOpts);
    $success = curl_exec($ch);
    $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
    curl_close($ch);
    if ($success === false && !headers_sent()) http_response_code(502);
    exit;
}

// HLS — fetch manifest, rewrite URLs
list($content, $httpCode, $contentType) = fetchUrl($streamUrl, $channelUA, $channelRef);
if ($httpCode !== 200 || $content === false) { http_response_code(502); die('Failed'); }

header('Content-Type: ' . ($contentType ?: 'application/vnd.apple.mpegurl'));
header('Access-Control-Allow-Origin: *');
header('Cache-Control: no-cache');

echo rewriteM3u8($content, $streamUrl, $result);
