<?php
require_once __DIR__ . '/config.php';

header('Content-Type: application/json; charset=utf-8');
header('Access-Control-Allow-Origin: *');
header('Cache-Control: no-cache, must-revalidate');

$action = $_GET['action'] ?? $_POST['action'] ?? 'channels';

// ===== HELPERS =====

$CAT_NAMES = [
    'sports' => '🏅 رياضة',
    'news' => '📰 أخبار',
    'movies' => '🎬 أفلام',
    'series' => '📺 مسلسلات',
    'kids' => '👶 أطفال',
    'documentary' => '🌍 وثائقيات',
    'religious' => '🕌 دينية',
    'educational' => '📚 تعليمية',
    'entertainment' => '🎉 ترفيه',
    'general' => '📡 عامة',
];

$CAT_ICONS = [
    'sports' => 'futbol', 'news' => 'newspaper', 'movies' => 'film',
    'series' => 'tv', 'kids' => 'child', 'documentary' => 'globe-africa',
    'religious' => 'mosque', 'educational' => 'graduation-cap', 'entertainment' => 'gems',
    'general' => 'satellite-dish',
];

function catName($slug) {
    global $CAT_NAMES;
    return $CAT_NAMES[$slug] ?? $slug;
}
function catIcon($slug) {
    global $CAT_ICONS;
    return $CAT_ICONS[$slug] ?? 'tv';
}

// Native clients share the same PHP session as the website.
if ($action === 'auth') {
    $authAction = $_POST['auth_action'] ?? $_GET['auth_action'] ?? 'status';
    if ($authAction === 'status') {
        echo json_encode(['success' => true, 'data' => [
            'logged_in' => isLoggedIn(), 'email' => isLoggedIn() ? getUserEmail() : '',
        ]], JSON_UNESCAPED_UNICODE);
        exit;
    }
    if ($authAction === 'logout') {
        $_SESSION = [];
        if (ini_get('session.use_cookies')) {
            $params = session_get_cookie_params();
            setcookie(session_name(), '', time() - 42000, $params['path'], $params['domain'] ?? '', (bool)$params['secure'], (bool)$params['httponly']);
        }
        session_destroy();
        echo json_encode(['success' => true, 'data' => ['logged_in' => false]], JSON_UNESCAPED_UNICODE);
        exit;
    }
    if (!in_array($authAction, ['login', 'register'], true) || $_SERVER['REQUEST_METHOD'] !== 'POST') {
        http_response_code(400);
        echo json_encode(['success' => false, 'error' => 'إجراء مصادقة غير صالح'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $email = trim($_POST['email'] ?? '');
    $password = $_POST['password'] ?? '';
    if (!filter_var($email, FILTER_VALIDATE_EMAIL) || $password === '') {
        http_response_code(422);
        echo json_encode(['success' => false, 'error' => 'أدخل بريداً إلكترونياً وكلمة مرور صحيحة'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $db = getDB();
    if ($authAction === 'register') {
        if (strlen($password) < 6) {
            http_response_code(422);
            echo json_encode(['success' => false, 'error' => 'كلمة المرور يجب أن تكون 6 أحرف على الأقل'], JSON_UNESCAPED_UNICODE);
            exit;
        }
        try {
            $stmt = $db->prepare('INSERT INTO users (email, password_hash) VALUES (?, ?)');
            $stmt->execute([$email, password_hash($password, PASSWORD_DEFAULT)]);
            $userId = (int)$db->lastInsertId();
        } catch (PDOException $e) {
            http_response_code(409);
            echo json_encode(['success' => false, 'error' => 'البريد الإلكتروني مستخدم مسبقاً'], JSON_UNESCAPED_UNICODE);
            exit;
        }
    } else {
        $stmt = $db->prepare('SELECT id, email, password_hash FROM users WHERE email = ?');
        $stmt->execute([$email]);
        $user = $stmt->fetch();
        if (!$user || !password_verify($password, $user['password_hash'])) {
            http_response_code(401);
            echo json_encode(['success' => false, 'error' => 'البريد أو كلمة المرور غير صحيحة'], JSON_UNESCAPED_UNICODE);
            exit;
        }
        $userId = (int)$user['id'];
        $email = $user['email'];
    }
    session_regenerate_id(true);
    $_SESSION['user_id'] = $userId;
    $_SESSION['user_email'] = $email;
    echo json_encode(['success' => true, 'data' => ['logged_in' => true, 'email' => $email]], JSON_UNESCAPED_UNICODE);
    exit;
}

// Signed, short-lived URLs let Media3 use the existing HLS-aware stream proxy.
if ($action === 'channel_streams') {
    $channelId = (int)($_GET['id'] ?? 0);
    $channel = $channelId ? getChannelById($channelId) : null;
    if (!$channel) {
        http_response_code(404);
        echo json_encode(['success' => false, 'error' => 'القناة غير موجودة'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $streams = [];
    foreach (getStreamUrls($channel) as $index => $upstreamUrl) {
        $streams[] = [
            'name' => 'مسار ' . ($index + 1),
            'type' => preg_match('/\.m3u8(?:$|[?#])/i', $upstreamUrl) ? 'hls' : (preg_match('/\.mpd(?:$|[?#])/i', $upstreamUrl) ? 'dash' : 'direct'),
            'url' => 'proxy.php?token=' . rawurlencode(generateToken($channelId, $index)),
        ];
    }
    echo json_encode(['success' => true, 'data' => [
        'channel' => ['id' => $channel['id'], 'name' => $channel['name']], 'streams' => $streams,
    ]], JSON_UNESCAPED_UNICODE);
    exit;
}

// Detect Arabic channels by script or known Arabic TV patterns in Latin
function isArabicChannel($name) {
    // Arabic Unicode script
    if (preg_match('/\p{Arabic}/u', $name)) return true;

    $n = strtolower($name);

    // Arabic countries & region names
    if (preg_match('/\b(algeria|egypt|saudi|arabia|qatar|uae|emirates|dubai|abu.?dhabi|sharjah|ajman|kuwait|oman|bahrain|iraq|jordan|lebanon|syria|yemen|libya|sudan|morocco|tunisia|palestine|somalia|mauritania|djibouti|comoros|arab)\b/i', $n)) return true;

    // Arabic channel networks & known brands
    if (preg_match('/\b(al.?jazeera|al.?arabiya|mbc|rotana|osc|be.?in|al.?hurra|al.?mayadeen|al.?ghad|sky.?news.?arabia|france.?24.?arab|i24|trt.?arab|dw.?arab|alarab|alrai|rum.?online|ur.?rouba|add.?tv|shahed|شاهد|al.?sharq|watan|al.?hadath|al.?qarra|al.?majd|al.?resala|al.?nas|al.?khalij|al.?thaqafiya|al.?iraqiya|al.?sumaria|al.?furat|al.?sharqiya|al.?falluja|al.?anbar|al.?taghier|al.?kawthar|al.?fayhaa|al.?salam|al.?noor|al.?eman|al.?iman|al.?zahra|al.?television|syria.?tv|dubai.?tv|abu.?dhabi|ajman.?tv|sharjah.?tv|ras.?al.?khaimah|al.?ain|al.?dhafra)\b/i', $n)) return true;

    // Arabic network prefixes
    if (preg_match('/^(al|el)\s/i', $n) && preg_match('/\b(tv|channel|news|sport|cinema|film|drama|kid|family|entertainment|general|live|hd)\b/i', $n)) return true;

    // Cities & regions known as Arabic
    if (preg_match('/\b(cairo|baghdad|damascus|beirut|amman|riyadh|doha|muscat|manama|kuwait|jeddah|mecca|medina|tripoli|alexandria|casa.?blanca|rabat|tunis|algiers|khartoum|sana|gaza|ramallah|najaf|karbala|basra|mosul|erbil|sulaymaniyah)\b/i', $n)) return true;

    return false;
}

// ===== HANDLERS =====

if ($action === 'categories') {
    $cats = [];
    foreach (getChannels() as $ch) {
        $slug = $ch['category'] ?? 'general';
        if (!isset($cats[$slug])) {
            $cats[$slug] = ['slug' => $slug, 'name' => catName($slug), 'icon' => catIcon($slug), 'count' => 0];
        }
        $cats[$slug]['count']++;
    }
    usort($cats, function ($a, $b) { return $b['count'] - $a['count']; });
    echo json_encode(['success' => true, 'data' => array_values($cats)], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'channels') {
    $page = max(1, (int)($_GET['page'] ?? 1));
    $perPage = max(1, min(60, (int)($_GET['per_page'] ?? 24)));
    $category = $_GET['category'] ?? '';
    $search = trim($_GET['search'] ?? '');

    $filtered = [];
    foreach (getChannels() as $ch) {
        $cat = $ch['category'] ?? 'general';
        if ($category && $category !== 'all' && $cat !== $category) continue;
        if ($search && !preg_match('/' . preg_quote($search, '/') . '/ui', $ch['name'])) continue;
        $filtered[] = $ch;
    }

    // Arabic channels first (detect by script + known Arabic names in Latin script)
    usort($filtered, function ($a, $b) {
        $aAr = isArabicChannel($a['name']) ? 0 : 1;
        $bAr = isArabicChannel($b['name']) ? 0 : 1;
        return $aAr - $bAr;
    });

    $total = count($filtered);
    $pages = max(1, ceil($total / $perPage));
    $offset = ($page - 1) * $perPage;
    $slice = array_slice($filtered, $offset, $perPage);

    echo json_encode([
        'success' => true,
        'data' => [
            'channels' => array_map(function ($ch) {
                $cat = $ch['category'] ?? 'general';
                return [
                    'id' => $ch['id'],
                    'name' => $ch['name'],
                    'cover_image' => $ch['cover_image'] ?? '',
                    'category' => $cat,
                    'cat_name' => catName($cat),
                    'url' => 'player.php?token=' . generateToken($ch['id'], 0),
                ];
            }, $slice),
            'pagination' => [
                'page' => $page,
                'per_page' => $perPage,
                'total' => $total,
                'pages' => $pages,
                'has_more' => $page < $pages,
            ],
        ],
    ], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'featured') {
    $cats = [];
    foreach (getChannels() as $ch) {
        $slug = $ch['category'] ?? 'general';
        if (!isset($cats[$slug])) $cats[$slug] = [];
        if (count($cats[$slug]) < 8) {
            $cats[$slug][] = [
                'id' => $ch['id'],
                'name' => $ch['name'],
                'cover_image' => $ch['cover_image'] ?? '',
                'category' => $slug,
                'cat_name' => catName($slug),
                'url' => 'player.php?token=' . generateToken($ch['id'], 0),
            ];
        }
    }
    $result = [];
    foreach ($cats as $slug => $items) {
        $result[] = [
            'slug' => $slug,
            'name' => catName($slug),
            'icon' => catIcon($slug),
            'channels' => $items,
        ];
    }
    echo json_encode(['success' => true, 'data' => $result], JSON_UNESCAPED_UNICODE);
    exit;
}

// ===== VOD (MOVIES & SERIES) ENDPOINTS =====

$lang = $_GET['lang'] ?? 'ar';

if ($action === 'movies') {
    $category = $_GET['category'] ?? 'popular';
    $page = max(1, (int)($_GET['page'] ?? 1));
    $genre = !empty($_GET['genre']) ? (int)$_GET['genre'] : null;
    $data = tmdb_get_movies($category, $page, $lang, $genre);
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'series') {
    $category = $_GET['category'] ?? 'popular';
    $page = max(1, (int)($_GET['page'] ?? 1));
    $genre = !empty($_GET['genre']) ? (int)$_GET['genre'] : null;
    $data = tmdb_get_series($category, $page, $lang, $genre);
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'movie_details') {
    $id = (int)($_GET['id'] ?? 0);
    if (!$id) {
        echo json_encode(['success' => false, 'error' => 'Missing ID']);
        exit;
    }
    $data = tmdb_get_movie_details($id, $lang);
    echo json_encode(['success' => (bool)$data, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'series_details') {
    $id = (int)($_GET['id'] ?? 0);
    if (!$id) {
        echo json_encode(['success' => false, 'error' => 'Missing ID']);
        exit;
    }
    $data = tmdb_get_series_details($id, $lang);
    echo json_encode(['success' => (bool)$data, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'season_episodes') {
    $seriesId = (int)($_GET['series_id'] ?? 0);
    $season = max(1, (int)($_GET['season'] ?? 1));
    $data = tmdb_get_season_episodes($seriesId, $season, $lang);
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'genres') {
    $type = $_GET['type'] ?? 'movie';
    $data = tmdb_get_genres($type, $lang);
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'search_vod') {
    $query = trim($_GET['query'] ?? '');
    $type = $_GET['type'] ?? 'multi';
    $page = max(1, (int)($_GET['page'] ?? 1));
    if (empty($query)) {
        echo json_encode(['success' => true, 'data' => []]);
        exit;
    }
    $data = tmdb_search($query, $type, $page, $lang);
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'streams') {
    $type = $_GET['type'] ?? 'movie';
    $tmdbId = (int)($_GET['tmdb_id'] ?? 0);
    $imdbId = trim($_GET['imdb_id'] ?? '');
    $season = max(1, (int)($_GET['season'] ?? 1));
    $episode = max(1, (int)($_GET['episode'] ?? 1));
    if (!in_array($type, ['movie', 'series'], true) || $tmdbId < 1) {
        http_response_code(400);
        echo json_encode(['success' => false, 'error' => 'Invalid media request'], JSON_UNESCAPED_UNICODE);
        exit;
    }

    $userId = getUserId();

    // If imdbId is empty, try to fetch it automatically from TMDB
    if (empty($imdbId) && $tmdbId > 0) {
        if ($type === 'movie') {
            $details = tmdb_get_movie_details($tmdbId, 'en-US');
            $imdbId = $details['imdb_id'] ?? '';
        } else {
            $details = tmdb_get_series_details($tmdbId, 'en-US');
            $imdbId = $details['imdb_id'] ?? '';
        }
    }

    $streams = ProviderManager::resolveStreams($type, $tmdbId, $imdbId, $season, $episode, $userId);
    echo json_encode(['success' => true, 'data' => [
        'streams' => $streams,
        'imdb_id' => $imdbId,
        'tmdb_id' => $tmdbId,
        'type' => $type,
        'season' => $season,
        'episode' => $episode,
        'has_realdebrid' => !empty(getUserRealDebridKey($userId)),
        'source_configured' => true
    ]], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'get_addons') {
    $userId = getUserId();
    $addons = $userId ? getUserAddons($userId) : [];
    $rdKey = $userId ? getUserRealDebridKey($userId) : (defined('GLOBAL_REALDEBRID_KEY') ? GLOBAL_REALDEBRID_KEY : '');
    echo json_encode([
        'success' => true,
        'data' => [
            'addons' => $addons,
            'has_realdebrid' => !empty($rdKey),
            'realdebrid_masked' => !empty($rdKey) ? substr($rdKey, 0, 4) . '••••' . substr($rdKey, -3) : ''
        ]
    ], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'add_addon') {
    $userId = getUserId();
    if (!$userId) {
        http_response_code(401);
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $name = trim($_POST['name'] ?? '');
    $url = trim($_POST['manifest_url'] ?? $_POST['url'] ?? '');
    if (empty($url)) {
        echo json_encode(['success' => false, 'error' => 'رابط المانيفست مطلوب'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $testResult = UserStremioProvider::testManifest($url);
    if (!$testResult['valid']) {
        echo json_encode(['success' => false, 'error' => 'تعذر الاتصال بالإضافة: ' . ($testResult['error'] ?? 'رابط غير صالح')], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $addonName = $name ?: ($testResult['name'] ?? 'إضافة Stremio');
    addUserAddon($userId, $addonName, $url);
    echo json_encode([
        'success' => true,
        'message' => 'تمت إضافة ' . $addonName . ' بنجاح!',
        'addons' => getUserAddons($userId)
    ], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'remove_addon') {
    $userId = getUserId();
    if (!$userId) {
        http_response_code(401);
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $addonId = trim($_POST['addon_id'] ?? '');
    removeUserAddon($userId, $addonId);
    echo json_encode(['success' => true, 'addons' => getUserAddons($userId)], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'toggle_addon') {
    $userId = getUserId();
    if (!$userId) {
        http_response_code(401);
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $addonId = trim($_POST['addon_id'] ?? '');
    $enabled = !empty($_POST['enabled']);
    toggleUserAddon($userId, $addonId, $enabled);
    echo json_encode(['success' => true, 'addons' => getUserAddons($userId)], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'save_realdebrid') {
    $userId = getUserId();
    if (!$userId) {
        http_response_code(401);
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $key = trim($_POST['api_key'] ?? '');
    setUserRealDebridKey($userId, $key);
    echo json_encode([
        'success' => true,
        'message' => !empty($key) ? 'تم حفظ وتفعيل مفتاح Real-Debrid بنجاح!' : 'تمت إزالة مفتاح Real-Debrid',
        'has_realdebrid' => !empty($key)
    ], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'save_source') {
    $userId = getUserId();
    if (!$userId) {
        http_response_code(401);
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $url = trim($_POST['source_url'] ?? '');
    if (empty($url)) {
        setUserStreamSource($userId, '');
        echo json_encode(['success' => true, 'message' => 'تم حذف المصدر بنجاح', 'source_url' => ''], JSON_UNESCAPED_UNICODE);
        exit;
    }

    $testResult = UserStremioProvider::testManifest($url);
    if (!$testResult['valid']) {
        echo json_encode([
            'success' => false,
            'error' => 'invalid_manifest',
            'message' => 'تعذر الاتصال بالمصدر أو أنه ليس رابط Stremio / Torrentio Manifest صالح: ' . ($testResult['error'] ?? '')
        ], JSON_UNESCAPED_UNICODE);
        exit;
    }

    setUserStreamSource($userId, $url);
    echo json_encode([
        'success' => true,
        'message' => 'تم حفظ وربط المصدر بحسابك بنجاح!',
        'source_url' => $url,
        'manifest' => $testResult
    ], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'test_source') {
    $url = trim($_POST['source_url'] ?? $_GET['source_url'] ?? '');
    if (empty($url) && isLoggedIn()) {
        $url = getUserStreamSource(getUserId());
    }
    if (empty($url)) {
        echo json_encode(['success' => false, 'error' => 'الرجاء إدخال رابط المصدر للاختبار'], JSON_UNESCAPED_UNICODE);
        exit;
    }
    $res = UserStremioProvider::testManifest($url);
    echo json_encode(['success' => $res['valid'], 'data' => $res], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'get_source') {
    $userId = getUserId();
    $url = $userId ? getUserStreamSource($userId) : '';
    echo json_encode(['success' => true, 'data' => ['source_url' => $url, 'is_logged_in' => (bool)$userId]], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'watch_history_vod') {
    $userId = getUserId();
    $data = $userId ? getUserWatchHistoryVod($userId, 50) : [];
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'delete_watch_progress') {
    $userId = getUserId();
    $id = (int)($_POST['id'] ?? 0);
    if (!$userId || !$id) {
        echo json_encode(['success' => false, 'error' => 'طلب غير صالح']);
        exit;
    }
    deleteWatchProgressItem($userId, $id);
    echo json_encode(['success' => true]);
    exit;
}

if ($action === 'clear_watch_progress') {
    $userId = getUserId();
    if (!$userId) {
        echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً']);
        exit;
    }
    clearAllWatchProgress($userId);
    echo json_encode(['success' => true]);
    exit;
}

if ($action === 'save_progress') {
    $userId = getUserId();
    $mediaType = $_POST['media_type'] ?? 'movie';
    $tmdbId = (int)($_POST['tmdb_id'] ?? 0);
    $title = trim($_POST['title'] ?? '');
    $poster = trim($_POST['poster'] ?? '');
    $season = (int)($_POST['season'] ?? 1);
    $episode = (int)($_POST['episode'] ?? 1);
    $episodeTitle = trim($_POST['episode_title'] ?? '');
    $currentTime = (float)($_POST['current_time'] ?? 0);
    $duration = (float)($_POST['duration'] ?? 0);

    if ($userId && $tmdbId) {
        saveWatchProgress($userId, $mediaType, $tmdbId, $title, $poster, $season, $episode, $episodeTitle, $currentTime, $duration);
    }
    echo json_encode(['success' => true]);
    exit;
}

if ($action === 'continue_watching') {
    $userId = getUserId();
    $data = $userId ? getContinueWatching($userId) : [];
    echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
    exit;
}

if ($action === 'watchlist') {
    $userId = getUserId();
    $method = $_SERVER['REQUEST_METHOD'];
    if ($method === 'POST') {
        if (!$userId) {
            echo json_encode(['success' => false, 'error' => 'Login required']);
            exit;
        }
        $mediaType = $_POST['media_type'] ?? 'movie';
        $tmdbId = (int)($_POST['tmdb_id'] ?? 0);
        $title = trim($_POST['title'] ?? '');
        $poster = trim($_POST['poster'] ?? '');
        $rating = (float)($_POST['rating'] ?? 0);
        $res = toggleWatchlist($userId, $mediaType, $tmdbId, $title, $poster, $rating);
        echo json_encode(['success' => true, 'data' => $res]);
        exit;
    } else {
        $data = $userId ? getWatchlist($userId) : [];
        echo json_encode(['success' => true, 'data' => $data], JSON_UNESCAPED_UNICODE);
        exit;
    }
}

echo json_encode(['success' => false, 'error' => 'إجراء غير معروف']);

