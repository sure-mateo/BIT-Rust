<?php
error_reporting(0);
ini_set('display_errors', 0);

$secureSessionCookie = !empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off';
session_set_cookie_params(['path' => '/', 'httponly' => true, 'samesite' => 'Lax', 'secure' => $secureSessionCookie]);
session_start();

define('SITE_NAME', 'بت');
define('ENCRYPT_KEY', 'b1tL1v3#2024$Secur3!K3y@XyZ');
define('GLOBAL_REALDEBRID_KEY', getenv('BIT_REALDEBRID_KEY') ?: '');

$protocol = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off') ? 'https' : 'http';
$host = isset($_SERVER['HTTP_HOST']) ? $_SERVER['HTTP_HOST'] : 'bitlive.unaux.com';
define('SITE_URL', $protocol . '://' . $host);

// ===== DB (SQLite) =====
function getDB() {
    static $db = null;
    if ($db === null) {
        $dir = __DIR__ . '/data';
        if (!is_dir($dir)) mkdir($dir, 0755, true);
        $dbPath = $dir . '/app.db';
        $db = new PDO('sqlite:' . $dbPath, null, null, [
            PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,
            PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
            PDO::ATTR_EMULATE_PREPARES => false,
        ]);
        $db->exec('PRAGMA journal_mode=WAL');
        $db->exec('PRAGMA foreign_keys=ON');
        initDB($db);
    }
    return $db;
}

function initDB($db) {
    $db->exec("
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            email TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            stream_source_url TEXT DEFAULT '',
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS favorites (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            channel_id INTEGER NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(user_id, channel_id),
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS playlists (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS playlist_channels (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id INTEGER NOT NULL,
            channel_id INTEGER NOT NULL,
            position INTEGER DEFAULT 0,
            added_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS watch_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            channel_id INTEGER NOT NULL,
            watched_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS watch_progress (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            media_type TEXT NOT NULL,
            tmdb_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            poster TEXT,
            season INTEGER DEFAULT 1,
            episode INTEGER DEFAULT 1,
            episode_title TEXT,
            current_time REAL DEFAULT 0,
            duration REAL DEFAULT 0,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(user_id, media_type, tmdb_id, season, episode)
        );
        CREATE TABLE IF NOT EXISTS watchlist (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            media_type TEXT NOT NULL,
            tmdb_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            poster TEXT,
            rating REAL DEFAULT 0,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(user_id, media_type, tmdb_id),
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        );
    ");

    // Ensure stream_source_url and addon columns exist in users
    try {
        $cols = $db->query("PRAGMA table_info(users)")->fetchAll(PDO::FETCH_COLUMN, 1);
        if (!in_array('stream_source_url', $cols, true)) {
            $db->exec("ALTER TABLE users ADD COLUMN stream_source_url TEXT DEFAULT ''");
        }
        if (!in_array('stream_addons', $cols, true)) {
            $db->exec("ALTER TABLE users ADD COLUMN stream_addons TEXT DEFAULT ''");
        }
        if (!in_array('realdebrid_key', $cols, true)) {
            $db->exec("ALTER TABLE users ADD COLUMN realdebrid_key TEXT DEFAULT ''");
        }
    } catch (Exception $e) {}
}

// ===== USER HELPERS =====
function isLoggedIn() {
    return !empty($_SESSION['user_id']);
}

function getUserId() {
    return $_SESSION['user_id'] ?? 0;
}

function getUserEmail() {
    return $_SESSION['user_email'] ?? '';
}

function redirectIfLoggedIn() {
    if (isLoggedIn()) {
        header('Location: index.php');
        exit;
    }
}

function requireLogin() {
    if (!isLoggedIn()) {
        header('Location: login.php');
        exit;
    }
}

// ===== REGISTER =====
function handleRegister() {
    if ($_SERVER['REQUEST_METHOD'] !== 'POST') return '';
    $email = trim($_POST['email'] ?? '');
    $password = $_POST['password'] ?? '';
    if (!filter_var($email, FILTER_VALIDATE_EMAIL)) return 'البريد الإلكتروني غير صالح';
    if (strlen($password) < 6) return 'كلمة المرور يجب أن تكون 6 أحرف على الأقل';
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM users WHERE email = ?');
    $stmt->execute([$email]);
    if ($stmt->fetch()) return 'البريد الإلكتروني مستخدم مسبقاً';
    $hash = password_hash($password, PASSWORD_DEFAULT);
    $stmt = $db->prepare('INSERT INTO users (email, password_hash) VALUES (?, ?)');
    $stmt->execute([$email, $hash]);
    $_SESSION['user_id'] = (int)$db->lastInsertId();
    $_SESSION['user_email'] = $email;
    header('Location: index.php');
    exit;
}

// ===== LOGIN =====
function handleLogin() {
    if ($_SERVER['REQUEST_METHOD'] !== 'POST') return '';
    $email = trim($_POST['email'] ?? '');
    $password = $_POST['password'] ?? '';
    if (empty($email) || empty($password)) return 'جميع الحقول مطلوبة';
    $db = getDB();
    $stmt = $db->prepare('SELECT id, email, password_hash FROM users WHERE email = ?');
    $stmt->execute([$email]);
    $user = $stmt->fetch();
    if (!$user || !password_verify($password, $user['password_hash'])) return 'البريد أو كلمة المرور غير صحيحة';
    $_SESSION['user_id'] = (int)$user['id'];
    $_SESSION['user_email'] = $user['email'];
    header('Location: index.php');
    exit;
}

// ===== FAVORITES =====
function toggleFavorite($userId, $channelId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM favorites WHERE user_id = ? AND channel_id = ?');
    $stmt->execute([$userId, $channelId]);
    if ($stmt->fetch()) {
        $db->prepare('DELETE FROM favorites WHERE user_id = ? AND channel_id = ?')->execute([$userId, $channelId]);
        return ['status' => 'removed', 'favorited' => false];
    } else {
        $db->prepare('INSERT INTO favorites (user_id, channel_id) VALUES (?, ?)')->execute([$userId, $channelId]);
        return ['status' => 'added', 'favorited' => true];
    }
}

function getFavorites($userId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT channel_id FROM favorites WHERE user_id = ? ORDER BY created_at DESC');
    $stmt->execute([$userId]);
    return $stmt->fetchAll(PDO::FETCH_COLUMN);
}

function isFavorited($userId, $channelId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM favorites WHERE user_id = ? AND channel_id = ?');
    $stmt->execute([$userId, $channelId]);
    return (bool)$stmt->fetch();
}

// ===== PLAYLISTS =====
function createPlaylist($userId, $name) {
    $name = trim($name);
    if (empty($name)) return false;
    $db = getDB();
    $stmt = $db->prepare('INSERT INTO playlists (user_id, name) VALUES (?, ?)');
    $stmt->execute([$userId, $name]);
    return (int)$db->lastInsertId();
}

function getPlaylists($userId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT p.*, (SELECT COUNT(*) FROM playlist_channels WHERE playlist_id = p.id) as channel_count FROM playlists p WHERE p.user_id = ? ORDER BY p.created_at DESC');
    $stmt->execute([$userId]);
    return $stmt->fetchAll();
}

function addToPlaylist($playlistId, $channelId, $userId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM playlists WHERE id = ? AND user_id = ?');
    $stmt->execute([$playlistId, $userId]);
    if (!$stmt->fetch()) return false;
    $stmt = $db->prepare('SELECT id FROM playlist_channels WHERE playlist_id = ? AND channel_id = ?');
    $stmt->execute([$playlistId, $channelId]);
    if ($stmt->fetch()) return true;
    $pos = $db->prepare('SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_channels WHERE playlist_id = ?');
    $pos->execute([$playlistId]);
    $nextPos = (int)$pos->fetchColumn();
    $stmt = $db->prepare('INSERT INTO playlist_channels (playlist_id, channel_id, position) VALUES (?, ?, ?)');
    $stmt->execute([$playlistId, $channelId, $nextPos]);
    return true;
}

function removeFromPlaylist($playlistId, $channelId, $userId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM playlists WHERE id = ? AND user_id = ?');
    $stmt->execute([$playlistId, $userId]);
    if (!$stmt->fetch()) return false;
    $db->prepare('DELETE FROM playlist_channels WHERE playlist_id = ? AND channel_id = ?')->execute([$playlistId, $channelId]);
    return true;
}

function deletePlaylist($playlistId, $userId) {
    $db = getDB();
    $stmt = $db->prepare('DELETE FROM playlists WHERE id = ? AND user_id = ?');
    $stmt->execute([$playlistId, $userId]);
    return $stmt->rowCount() > 0;
}

function getPlaylistChannels($playlistId, $userId) {
    $db = getDB();
    $stmt = $db->prepare('SELECT pc.channel_id, pc.position, pc.added_at FROM playlist_channels pc JOIN playlists p ON p.id = pc.playlist_id WHERE p.id = ? AND p.user_id = ? ORDER BY pc.position');
    $stmt->execute([$playlistId, $userId]);
    return $stmt->fetchAll();
}

// ===== HISTORY =====
function addWatchHistory($userId, $channelId) {
    $db = getDB();
    $stmt = $db->prepare('DELETE FROM watch_history WHERE user_id = ? AND channel_id = ?');
    $stmt->execute([$userId, $channelId]);
    $stmt = $db->prepare('INSERT INTO watch_history (user_id, channel_id) VALUES (?, ?)');
    $stmt->execute([$userId, $channelId]);
    $db->exec('DELETE FROM watch_history WHERE id NOT IN (SELECT id FROM watch_history WHERE user_id = ' . $userId . ' ORDER BY watched_at DESC LIMIT 50)');
}

function getWatchHistory($userId, $limit = 20) {
    $db = getDB();
    $stmt = $db->prepare('SELECT channel_id, watched_at FROM watch_history WHERE user_id = ? ORDER BY watched_at DESC LIMIT ?');
    $stmt->execute([$userId, $limit]);
    return $stmt->fetchAll();
}

// ===== CHANNELS =====
function getChannels() {
    static $channels = null;
    if ($channels === null) {
        $channels = include __DIR__ . '/channels-data.php';
    }
    return $channels;
}

function getChannelById($id) {
    foreach (getChannels() as $ch) {
        if ($ch['id'] == $id) return $ch;
    }
    return null;
}

function getStreamUrls($channel) {
    $candidates = (isset($channel['stream_urls']) && is_array($channel['stream_urls']))
        ? $channel['stream_urls']
        : [$channel['stream_url'] ?? ''];
    $urls = [];
    foreach ($candidates as $candidate) {
        if (!is_string($candidate)) continue;
        $candidate = trim($candidate);
        $parts = parse_url($candidate);
        if (!$parts || !in_array(strtolower($parts['scheme'] ?? ''), ['http', 'https'], true) || empty($parts['host'])) continue;
        if (!in_array($candidate, $urls, true)) $urls[] = $candidate;
    }
    return $urls;
}

function getStreamUrl($channel, $index = 0) {
    $urls = getStreamUrls($channel);
    return $urls[$index] ?? '';
}

function getStreamCount($channel) {
    return count(getStreamUrls($channel));
}

function generateToken($channelId, $streamIndex = 0) {
    $time = time();
    $hash = hash_hmac('sha256', $channelId . '|' . $streamIndex . '|' . $time, ENCRYPT_KEY);
    return base64_encode($channelId . '|' . $streamIndex . '|' . $time . '|' . $hash);
}

function validateToken($token) {
    $data = base64_decode($token);
    if (!$data) return false;
    $parts = explode('|', $data);
    if (count($parts) !== 4) return false;
    list($channelId, $streamIndex, $time, $hash) = $parts;
    if (time() - $time > 7200) return false;
    $expected = hash_hmac('sha256', $channelId . '|' . $streamIndex . '|' . $time, ENCRYPT_KEY);
    return hash_equals($expected, $hash) ? ['id' => $channelId, 'stream' => (int)$streamIndex] : false;
}

// ===== USER STREAM SOURCE HELPERS =====
function getUserStreamSource($userId) {
    if (!$userId) return '';
    $db = getDB();
    $stmt = $db->prepare('SELECT stream_source_url FROM users WHERE id = ?');
    $stmt->execute([$userId]);
    $res = $stmt->fetchColumn();
    return $res ? trim($res) : '';
}

function setUserStreamSource($userId, $url) {
    if (!$userId) return false;
    $url = trim($url);
    if (stripos($url, 'stremio://') === 0) {
        $url = 'https://' . substr($url, 10);
    }
    $db = getDB();
    $stmt = $db->prepare('UPDATE users SET stream_source_url = ? WHERE id = ?');
    $res = $stmt->execute([$url, $userId]);
    if (!empty($url)) {
        addUserAddon($userId, 'إضافة Stremio', $url);
    }
    return $res;
}

// ===== MULTI-ADDON & REAL-DEBRID HELPERS =====
function getUserAddons($userId) {
    if (!$userId) return [];
    $db = getDB();
    $stmt = $db->prepare('SELECT stream_addons, stream_source_url FROM users WHERE id = ?');
    $stmt->execute([$userId]);
    $row = $stmt->fetch();
    if (!$row) return [];

    $addons = [];
    if (!empty($row['stream_addons'])) {
        $decoded = json_decode($row['stream_addons'], true);
        if (is_array($decoded)) {
            $addons = $decoded;
        }
    }
    if (empty($addons) && !empty($row['stream_source_url'])) {
        $addons[] = [
            'id' => 'addon_' . substr(md5($row['stream_source_url']), 0, 8),
            'name' => 'إضافة Torrentio',
            'url' => $row['stream_source_url'],
            'enabled' => true
        ];
    }
    return $addons;
}

function saveUserAddons($userId, array $addons) {
    if (!$userId) return false;
    $db = getDB();
    $stmt = $db->prepare('UPDATE users SET stream_addons = ? WHERE id = ?');
    return $stmt->execute([json_encode(array_values($addons), JSON_UNESCAPED_UNICODE), $userId]);
}

function addUserAddon($userId, $name, $url) {
    if (!$userId || empty($url)) return false;
    $url = trim($url);
    if (stripos($url, 'stremio://') === 0) {
        $url = 'https://' . substr($url, 10);
    }
    $addons = getUserAddons($userId);
    foreach ($addons as $ad) {
        if ($ad['url'] === $url) return true;
    }
    $addons[] = [
        'id' => 'addon_' . uniqid(),
        'name' => trim($name) ?: 'إضافة Stremio',
        'url' => $url,
        'enabled' => true
    ];
    return saveUserAddons($userId, $addons);
}

function removeUserAddon($userId, $addonId) {
    if (!$userId || empty($addonId)) return false;
    $addons = getUserAddons($userId);
    $filtered = array_filter($addons, function ($ad) use ($addonId) {
        return ($ad['id'] !== $addonId);
    });
    return saveUserAddons($userId, $filtered);
}

function toggleUserAddon($userId, $addonId, $enabled) {
    if (!$userId || empty($addonId)) return false;
    $addons = getUserAddons($userId);
    foreach ($addons as &$ad) {
        if ($ad['id'] === $addonId) {
            $ad['enabled'] = (bool)$enabled;
        }
    }
    return saveUserAddons($userId, $addons);
}

function getUserRealDebridKey($userId) {
    if (!$userId) return defined('GLOBAL_REALDEBRID_KEY') ? GLOBAL_REALDEBRID_KEY : '';
    $db = getDB();
    $stmt = $db->prepare('SELECT realdebrid_key FROM users WHERE id = ?');
    $stmt->execute([$userId]);
    $key = trim($stmt->fetchColumn() ?: '');
    if (!empty($key)) return $key;
    return defined('GLOBAL_REALDEBRID_KEY') ? GLOBAL_REALDEBRID_KEY : '';
}

function setUserRealDebridKey($userId, $key) {
    if (!$userId) return false;
    $key = trim($key);
    $db = getDB();
    $stmt = $db->prepare('UPDATE users SET realdebrid_key = ? WHERE id = ?');
    return $stmt->execute([$key, $userId]);
}

// ===== VOD & WATCH PROGRESS HELPERS =====
function saveWatchProgress($userId, $mediaType, $tmdbId, $title, $poster, $season = 1, $episode = 1, $episodeTitle = '', $currentTime = 0, $duration = 0) {
    if (!$userId || !$tmdbId) return false;
    $db = getDB();
    $stmt = $db->prepare('
        INSERT INTO watch_progress (user_id, media_type, tmdb_id, title, poster, season, episode, episode_title, current_time, duration, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP)
        ON CONFLICT(user_id, media_type, tmdb_id, season, episode)
        DO UPDATE SET title = CASE WHEN excluded.title != "" THEN excluded.title ELSE watch_progress.title END,
                      poster = CASE WHEN excluded.poster != "" THEN excluded.poster ELSE watch_progress.poster END,
                      episode_title = CASE WHEN excluded.episode_title != "" THEN excluded.episode_title ELSE watch_progress.episode_title END,
                      current_time = excluded.current_time,
                      duration = excluded.duration,
                      updated_at = CURRENT_TIMESTAMP
    ');
    return $stmt->execute([$userId, $mediaType, $tmdbId, $title, $poster, $season, $episode, $episodeTitle, $currentTime, $duration]);
}

function getContinueWatching($userId, $limit = 12) {
    if (!$userId) return [];
    $db = getDB();
    $stmt = $db->prepare('
        SELECT * FROM watch_progress 
        WHERE user_id = ? AND duration > 0 AND current_time > 5 AND (current_time / duration) < 0.95 
        ORDER BY updated_at DESC LIMIT ?
    ');
    $stmt->execute([$userId, $limit]);
    return $stmt->fetchAll();
}

function getUserWatchHistoryVod($userId, $limit = 50) {
    if (!$userId) return [];
    $db = getDB();
    $stmt = $db->prepare('
        SELECT * FROM watch_progress 
        WHERE user_id = ? 
        ORDER BY updated_at DESC LIMIT ?
    ');
    $stmt->execute([$userId, $limit]);
    return $stmt->fetchAll();
}

function getMediaWatchProgress($userId, $mediaType, $tmdbId, $season = 1, $episode = 1) {
    if (!$userId) return null;
    $db = getDB();
    $stmt = $db->prepare('
        SELECT current_time, duration, updated_at FROM watch_progress 
        WHERE user_id = ? AND media_type = ? AND tmdb_id = ? AND season = ? AND episode = ?
    ');
    $stmt->execute([$userId, $mediaType, $tmdbId, $season, $episode]);
    return $stmt->fetch() ?: null;
}

function deleteWatchProgressItem($userId, $id) {
    if (!$userId) return false;
    $db = getDB();
    $stmt = $db->prepare('DELETE FROM watch_progress WHERE id = ? AND user_id = ?');
    return $stmt->execute([$id, $userId]);
}

function clearAllWatchProgress($userId) {
    if (!$userId) return false;
    $db = getDB();
    $stmt = $db->prepare('DELETE FROM watch_progress WHERE user_id = ?');
    return $stmt->execute([$userId]);
}

function toggleWatchlist($userId, $mediaType, $tmdbId, $title, $poster, $rating = 0) {
    if (!$userId) return false;
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM watchlist WHERE user_id = ? AND media_type = ? AND tmdb_id = ?');
    $stmt->execute([$userId, $mediaType, $tmdbId]);
    if ($stmt->fetch()) {
        $del = $db->prepare('DELETE FROM watchlist WHERE user_id = ? AND media_type = ? AND tmdb_id = ?');
        $del->execute([$userId, $mediaType, $tmdbId]);
        return ['watchlisted' => false];
    } else {
        $ins = $db->prepare('INSERT INTO watchlist (user_id, media_type, tmdb_id, title, poster, rating) VALUES (?, ?, ?, ?, ?, ?)');
        $ins->execute([$userId, $mediaType, $tmdbId, $title, $poster, $rating]);
        return ['watchlisted' => true];
    }
}

function getWatchlist($userId) {
    if (!$userId) return [];
    $db = getDB();
    $stmt = $db->prepare('SELECT * FROM watchlist WHERE user_id = ? ORDER BY created_at DESC');
    $stmt->execute([$userId]);
    return $stmt->fetchAll();
}

function isWatchlisted($userId, $mediaType, $tmdbId) {
    if (!$userId) return false;
    $db = getDB();
    $stmt = $db->prepare('SELECT id FROM watchlist WHERE user_id = ? AND media_type = ? AND tmdb_id = ?');
    $stmt->execute([$userId, $mediaType, $tmdbId]);
    return (bool)$stmt->fetch();
}

require_once __DIR__ . '/tmdb.php';
require_once __DIR__ . '/providers.php';

