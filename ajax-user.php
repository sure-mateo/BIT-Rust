<?php
require_once __DIR__ . '/config.php';
header('Content-Type: application/json; charset=utf-8');
header('Access-Control-Allow-Origin: *');

$userId = getUserId();
$action = $_GET['action'] ?? $_POST['action'] ?? '';

if (!$userId) {
    echo json_encode(['success' => false, 'error' => 'يجب تسجيل الدخول أولاً']);
    exit;
}

$channels = getChannels();
$chMap = [];
foreach ($channels as $ch) $chMap[$ch['id']] = $ch;

switch ($action) {

    // ===== FAVORITES =====
    case 'toggle_favorite':
        $cid = (int)($_POST['channel_id'] ?? $_GET['channel_id'] ?? 0);
        if (!$cid || !isset($chMap[$cid])) {
            echo json_encode(['success' => false, 'error' => 'قناة غير صالحة']);
            exit;
        }
        $result = toggleFavorite($userId, $cid);
        echo json_encode(['success' => true, 'data' => $result]);
        exit;

    case 'get_favorites':
        $ids = getFavorites($userId);
        $list = [];
        foreach ($ids as $cid) {
            if (isset($chMap[$cid])) {
                $ch = $chMap[$cid];
                $list[] = [
                    'id' => $ch['id'],
                    'name' => $ch['name'],
                    'cover_image' => $ch['cover_image'] ?? '',
                    'url' => 'player.php?token=' . generateToken($ch['id'], 0),
                ];
            }
        }
        echo json_encode(['success' => true, 'data' => $list]);
        exit;

    case 'check_favorite':
        $cid = (int)($_GET['channel_id'] ?? 0);
        echo json_encode(['success' => true, 'data' => ['favorited' => isFavorited($userId, $cid)]]);
        exit;

    // ===== PLAYLISTS =====
    case 'create_playlist':
        $name = trim($_POST['name'] ?? '');
        if (empty($name)) {
            echo json_encode(['success' => false, 'error' => 'الرجاء إدخال اسم']);
            exit;
        }
        $id = createPlaylist($userId, $name);
        echo json_encode(['success' => true, 'data' => ['id' => $id, 'name' => $name]]);
        exit;

    case 'get_playlists':
        $list = getPlaylists($userId);
        echo json_encode(['success' => true, 'data' => $list]);
        exit;

    case 'add_to_playlist':
        $pid = (int)($_POST['playlist_id'] ?? 0);
        $cid = (int)($_POST['channel_id'] ?? 0);
        if (!$pid || !$cid || !isset($chMap[$cid])) {
            echo json_encode(['success' => false, 'error' => 'بيانات غير صالحة']);
            exit;
        }
        addToPlaylist($pid, $cid, $userId);
        echo json_encode(['success' => true]);
        exit;

    case 'remove_from_playlist':
        $pid = (int)($_POST['playlist_id'] ?? 0);
        $cid = (int)($_POST['channel_id'] ?? 0);
        removeFromPlaylist($pid, $cid, $userId);
        echo json_encode(['success' => true]);
        exit;

    case 'delete_playlist':
        $pid = (int)($_POST['playlist_id'] ?? 0);
        deletePlaylist($pid, $userId);
        echo json_encode(['success' => true]);
        exit;

    // ===== HISTORY =====
    case 'add_history':
        $cid = (int)($_POST['channel_id'] ?? 0);
        if (!$cid || !isset($chMap[$cid])) {
            echo json_encode(['success' => false, 'error' => 'قناة غير صالحة']);
            exit;
        }
        addWatchHistory($userId, $cid);
        echo json_encode(['success' => true]);
        exit;

    case 'get_history':
        $history = getWatchHistory($userId);
        $list = [];
        foreach ($history as $h) {
            $cid = $h['channel_id'];
            if (isset($chMap[$cid])) {
                $ch = $chMap[$cid];
                $list[] = [
                    'id' => $ch['id'],
                    'name' => $ch['name'],
                    'cover_image' => $ch['cover_image'] ?? '',
                    'watched_at' => $h['watched_at'],
                    'url' => 'player.php?token=' . generateToken($ch['id'], 0),
                ];
            }
        }
        echo json_encode(['success' => true, 'data' => $list]);
        exit;

    // ===== STREAM ADDONS & REAL-DEBRID =====
    case 'get_addons':
        $addons = getUserAddons($userId);
        $rdKey = getUserRealDebridKey($userId);
        echo json_encode([
            'success' => true,
            'data' => [
                'addons' => $addons,
                'has_realdebrid' => !empty($rdKey),
                'realdebrid_masked' => !empty($rdKey) ? substr($rdKey, 0, 4) . '••••' . substr($rdKey, -3) : '',
                'global_realdebrid' => defined('GLOBAL_REALDEBRID_KEY') && !empty(GLOBAL_REALDEBRID_KEY)
            ]
        ], JSON_UNESCAPED_UNICODE);
        exit;

    case 'add_addon':
        $url = trim($_POST['addon_url'] ?? $_POST['source_url'] ?? '');
        $name = trim($_POST['addon_name'] ?? '');
        if (empty($url)) {
            echo json_encode(['success' => false, 'error' => 'الرجاء إدخال رابط المانيفست']);
            exit;
        }
        $testResult = UserStremioProvider::testManifest($url);
        if (!$testResult['valid']) {
            echo json_encode(['success' => false, 'error' => 'تعذر التحقق من الإضافة: ' . ($testResult['error'] ?? 'الرابط غير صحيح')]);
            exit;
        }
        $addonName = $name ?: ($testResult['name'] ?? 'إضافة Stremio');
        addUserAddon($userId, $addonName, $url);
        echo json_encode([
            'success' => true,
            'message' => 'تمت إضافة ' . $addonName . ' بنجاح!',
            'data' => getUserAddons($userId)
        ], JSON_UNESCAPED_UNICODE);
        exit;

    case 'remove_addon':
        $addonId = trim($_POST['addon_id'] ?? '');
        if (empty($addonId)) {
            echo json_encode(['success' => false, 'error' => 'معرف الإضافة غير صالح']);
            exit;
        }
        removeUserAddon($userId, $addonId);
        echo json_encode(['success' => true, 'data' => getUserAddons($userId)], JSON_UNESCAPED_UNICODE);
        exit;

    case 'toggle_addon':
        $addonId = trim($_POST['addon_id'] ?? '');
        $enabled = !empty($_POST['enabled']);
        if (empty($addonId)) {
            echo json_encode(['success' => false, 'error' => 'معرف الإضافة غير صالح']);
            exit;
        }
        toggleUserAddon($userId, $addonId, $enabled);
        echo json_encode(['success' => true, 'data' => getUserAddons($userId)], JSON_UNESCAPED_UNICODE);
        exit;

    case 'save_realdebrid':
        $key = trim($_POST['api_key'] ?? '');
        setUserRealDebridKey($userId, $key);
        echo json_encode([
            'success' => true,
            'message' => !empty($key) ? 'تم حفظ وتفعيل مفتاح Real-Debrid بنجاح!' : 'تمت إزالة مفتاح Real-Debrid',
            'has_realdebrid' => !empty($key)
        ], JSON_UNESCAPED_UNICODE);
        exit;

    case 'get_realdebrid':
        $rdKey = getUserRealDebridKey($userId);
        echo json_encode([
            'success' => true,
            'data' => [
                'has_key' => !empty($rdKey),
                'masked' => !empty($rdKey) ? substr($rdKey, 0, 4) . '••••' . substr($rdKey, -3) : '',
                'global' => defined('GLOBAL_REALDEBRID_KEY') && !empty(GLOBAL_REALDEBRID_KEY)
            ]
        ], JSON_UNESCAPED_UNICODE);
        exit;

    // ===== STREAM SOURCE (Backwards compatibility) =====
    case 'save_source':
        $url = trim($_POST['source_url'] ?? '');
        if (empty($url)) {
            setUserStreamSource($userId, '');
            echo json_encode(['success' => true, 'message' => 'تم حذف المصدر', 'source_url' => '']);
            exit;
        }
        $testResult = UserStremioProvider::testManifest($url);
        if (!$testResult['valid']) {
            echo json_encode(['success' => false, 'error' => 'تعذر التحقق من رابط المصدر: ' . ($testResult['error'] ?? '')]);
            exit;
        }
        setUserStreamSource($userId, $url);
        echo json_encode(['success' => true, 'message' => 'تم حفظ المصدر بنجاح', 'source_url' => $url, 'manifest' => $testResult]);
        exit;

    case 'get_source':
        $url = getUserStreamSource($userId);
        echo json_encode(['success' => true, 'data' => ['source_url' => $url]]);
        exit;

    // ===== VOD PROGRESS & HISTORY =====
    case 'get_vod_history':
        $history = getUserWatchHistoryVod($userId, 50);
        echo json_encode(['success' => true, 'data' => $history]);
        exit;

    case 'delete_watch_progress':
        $id = (int)($_POST['id'] ?? 0);
        if (!$id) {
            echo json_encode(['success' => false, 'error' => 'معرف غير صالح']);
            exit;
        }
        deleteWatchProgressItem($userId, $id);
        echo json_encode(['success' => true]);
        exit;

    case 'clear_watch_progress':
        clearAllWatchProgress($userId);
        echo json_encode(['success' => true]);
        exit;

    default:
        echo json_encode(['success' => false, 'error' => 'إجراء غير معروف']);
        exit;
}
