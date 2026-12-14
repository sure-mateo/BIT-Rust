<?php
require_once __DIR__ . '/config.php';

define('ADMIN_USER', 'bitlive');
define('ADMIN_PASS', 'B1tL1v3@2024#SuperAdmin!Xyz');

$loggedIn = false;
if (isset($_SERVER['PHP_AUTH_USER']) && isset($_SERVER['PHP_AUTH_PW'])) {
    if ($_SERVER['PHP_AUTH_USER'] === ADMIN_USER && $_SERVER['PHP_AUTH_PW'] === ADMIN_PASS) {
        $loggedIn = true;
    }
}
if (!$loggedIn) {
    header('WWW-Authenticate: Basic realm="بت - لوحة الإدارة"');
    header('HTTP/1.0 401 Unauthorized');
    echo 'Unauthorized';
    exit;
}

// Stats
$channels = getChannels();
$db = getDB();
$totalUsers = $db->query('SELECT COUNT(*) FROM users')->fetchColumn();
$users = $db->query('SELECT id, email, created_at FROM users ORDER BY created_at DESC')->fetchAll();

$totalFavorites = $db->query('SELECT COUNT(*) FROM favorites')->fetchColumn();
$totalPlaylists = $db->query('SELECT COUNT(*) FROM playlists')->fetchColumn();
$totalHistory = $db->query('SELECT COUNT(*) FROM watch_history')->fetchColumn();

// Channel categories
$cats = [];
foreach ($channels as $ch) {
    $slug = $ch['category'] ?? 'general';
    if (!isset($cats[$slug])) $cats[$slug] = 0;
    $cats[$slug]++;
}
arsort($cats);
$catNames = [
    'sports' => 'رياضة', 'news' => 'أخبار', 'movies' => 'أفلام', 'series' => 'مسلسلات',
    'kids' => 'أطفال', 'documentary' => 'وثائقيات', 'religious' => 'دينية',
    'educational' => 'تعليمية', 'music' => 'موسيقى', 'entertainment' => 'ترفيه', 'general' => 'عامة'
];

$streamCount = 0;
foreach ($channels as $ch) {
    if (isset($ch['stream_urls'])) $streamCount += count($ch['stream_urls']);
    elseif (isset($ch['stream_url'])) $streamCount++;
}

// Handle delete user
if (isset($_GET['delete_user'])) {
    $did = (int)$_GET['delete_user'];
    $db->prepare('DELETE FROM users WHERE id = ?')->execute([$did]);
    $db->prepare('DELETE FROM favorites WHERE user_id = ?')->execute([$did]);
    $db->prepare('DELETE FROM playlists WHERE user_id = ?')->execute([$did]);
    $db->prepare('DELETE FROM watch_history WHERE user_id = ?')->execute([$did]);
    header('Location: admin.php');
    exit;
}

// Handle stats reset
if (isset($_GET['reset_history'])) {
    $db->exec('DELETE FROM watch_history');
    header('Location: admin.php');
    exit;
}
if (isset($_GET['reset_all'])) {
    $db->exec('DELETE FROM watch_history');
    $db->exec('DELETE FROM playlist_channels');
    $db->exec('DELETE FROM playlists');
    $db->exec('DELETE FROM favorites');
    $db->exec('DELETE FROM users');
    header('Location: admin.php');
    exit;
}
?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>لوحة الإدارة - بت</title>
    <link rel="icon" type="image/png" href="assets/images/logo.png">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@300;400;600;700;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    <style>
    *{margin:0;padding:0;box-sizing:border-box}
    body{font-family:'Cairo',sans-serif;background:#060a16;color:#fff;padding:20px}
    .admin-wrap{max-width:1200px;margin:0 auto}
    .admin-header{display:flex;align-items:center;justify-content:space-between;padding:16px 0;border-bottom:1px solid rgba(0,191,255,.1);margin-bottom:24px;flex-wrap:wrap;gap:10px}
    .admin-header h1{font-size:1.5rem;color:#00bfff;display:flex;align-items:center;gap:10px}
    .admin-header h1 i{font-size:1.3rem}
    .admin-header .sub{color:#7a8ba8;font-size:.85rem}

    .stats-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:12px;margin-bottom:30px}
    .stat-card{background:#0e1428;border:1px solid rgba(0,191,255,.07);border-radius:14px;padding:18px;text-align:center;transition:.3s}
    .stat-card:hover{border-color:rgba(0,191,255,.2);transform:translateY(-2px)}
    .stat-card .num{font-size:2rem;font-weight:900;color:#00bfff}
    .stat-card .lbl{color:#7a8ba8;font-size:.82rem;margin-top:4px}
    .stat-card .sub{font-size:.7rem;color:#4a5a75}

    .section{margin-bottom:30px}
    .section h2{font-size:1.1rem;font-weight:700;margin-bottom:14px;display:flex;align-items:center;gap:8px;color:#ccc}
    .section h2 i{color:#00bfff}

    table{width:100%;border-collapse:collapse;background:#0e1428;border-radius:12px;overflow:hidden;border:1px solid rgba(0,191,255,.07)}
    th{background:rgba(0,191,255,.06);color:#7a8ba8;font-size:.78rem;font-weight:700;padding:10px 14px;text-align:right}
    td{padding:9px 14px;font-size:.82rem;border-top:1px solid rgba(255,255,255,.03);color:#ccc}
    tr:hover td{background:rgba(255,255,255,.02)}
    .badge{display:inline-block;padding:2px 10px;border-radius:20px;font-size:.7rem;font-weight:700}
    .badge-sports{background:rgba(0,191,255,.12);color:#00bfff}
    .badge-news{background:rgba(255,193,7,.12);color:#ffc107}
    .badge-movies{background:rgba(156,39,176,.12);color:#ce93d8}
    .badge-kids{background:rgba(76,175,80,.12);color:#81c784}
    .badge-general{background:rgba(255,255,255,.06);color:#aaa}

    .admin-link{color:#00bfff;text-decoration:none;font-weight:600;font-size:.8rem}
    .admin-link:hover{text-decoration:underline}
    .admin-link.danger{color:#ff4757}
    .admin-link.danger:hover{color:#ff6b6b}

    .admin-actions{display:flex;gap:8px;flex-wrap:wrap;margin:10px 0}
    .admin-btn{display:inline-flex;align-items:center;gap:6px;padding:8px 18px;border-radius:10px;border:none;font-family:'Cairo',sans-serif;font-size:.8rem;font-weight:700;cursor:pointer;transition:.25s;text-decoration:none}
    .admin-btn.primary{background:#00bfff;color:#000}
    .admin-btn.primary:hover{background:#33ccff}
    .admin-btn.danger{background:rgba(255,71,87,.15);color:#ff4757;border:1px solid rgba(255,71,87,.2)}
    .admin-btn.danger:hover{background:rgba(255,71,87,.25)}
    .admin-btn.secondary{background:rgba(255,255,255,.05);color:#aaa;border:1px solid rgba(255,255,255,.08)}
    .admin-btn.secondary:hover{background:rgba(255,255,255,.1);color:#fff}

    .cat-list{display:flex;flex-wrap:wrap;gap:6px;margin:10px 0}
    .cat-item{background:#0e1428;border:1px solid rgba(0,191,255,.07);border-radius:8px;padding:6px 14px;font-size:.78rem;display:flex;align-items:center;gap:6px}
    .cat-item .count{color:#00bfff;font-weight:700}

    .user-row{display:flex;align-items:center;justify-content:space-between;padding:8px 12px;background:#0e1428;border:1px solid rgba(0,191,255,.05);border-radius:10px;margin-bottom:4px}
    .user-row .email{font-size:.85rem}
    .user-row .date{color:#7a8ba8;font-size:.75rem}
    .user-row .actions{display:flex;gap:6px}

    .admin-table-wrap{overflow-x:auto}

    @media(max-width:600px){
        body{padding:12px}
        .stats-grid{grid-template-columns:repeat(2,1fr)}
        .stat-card{padding:12px}
        .stat-card .num{font-size:1.4rem}
    }
    </style>
</head>
<body>
<div class="admin-wrap">
    <div class="admin-header">
        <div>
            <h1><i class="fas fa-shield-alt"></i> لوحة الإدارة</h1>
            <div class="sub">بت - بث مباشر</div>
        </div>
        <div>
            <a href="index.php" class="admin-link"><i class="fas fa-home"></i> الرئيسية</a>
        </div>
    </div>

    <!-- Stats -->
    <div class="stats-grid">
        <div class="stat-card"><div class="num"><?= count($channels) ?></div><div class="lbl">📺 القنوات</div><div class="sub"><?= $streamCount ?> رابط بث</div></div>
        <div class="stat-card"><div class="num"><?= $totalUsers ?></div><div class="lbl">👤 المستخدمين</div></div>
        <div class="stat-card"><div class="num"><?= $totalFavorites ?></div><div class="lbl">❤️ مفضلة</div></div>
        <div class="stat-card"><div class="num"><?= $totalPlaylists ?></div><div class="lbl">📋 قوائم</div></div>
        <div class="stat-card"><div class="num"><?= $totalHistory ?></div><div class="lbl">🕐 مشاهدات</div></div>
    </div>

    <!-- Categories -->
    <div class="section">
        <h2><i class="fas fa-tags"></i> توزيع التصنيفات</h2>
        <div class="cat-list">
            <?php foreach ($cats as $slug => $count): ?>
            <div class="cat-item"><span class="count"><?= $count ?></span> <?= $catNames[$slug] ?? $slug ?></div>
            <?php endforeach; ?>
        </div>
    </div>

    <!-- Controls -->
    <div class="section">
        <h2><i class="fas fa-tools"></i> الإجراءات السريعة</h2>
        <div class="admin-actions">
            <a href="admin.php?reset_history" class="admin-btn danger" onclick="return confirm('مسح سجل المشاهدة؟')"><i class="fas fa-trash"></i> مسح سجل المشاهدة</a>
            <a href="admin.php?reset_all" class="admin-btn danger" onclick="return confirm('⚠️ مسح كل بيانات المستخدمين؟ (مفضلة، قوائم، تاريخ، حسابات)')"><i class="fas fa-skull"></i> مسح كل شيء</a>
            <a href="cleanup.php" class="admin-btn primary"><i class="fas fa-broom"></i> تنظيف قنوات الموسيقى</a>
        </div>
    </div>

    <!-- Users -->
    <div class="section">
        <h2><i class="fas fa-users"></i> جميع المستخدمين (<?= count($users) ?>)</h2>
        <?php if (empty($users)): ?>
            <div style="color:#7a8ba8;padding:20px;text-align:center">لا يوجد مستخدمين بعد</div>
        <?php else: ?>
            <div class="admin-table-wrap">
            <table>
                <tr><th>#</th><th>البريد الإلكتروني</th><th>تاريخ التسجيل</th><th>الإجراءات</th></tr>
                <?php foreach ($users as $i => $u): ?>
                <tr>
                    <td style="color:#4a5a75"><?= $u['id'] ?></td>
                    <td><?= htmlspecialchars($u['email']) ?></td>
                    <td style="color:#7a8ba8;font-size:.75rem"><?= $u['created_at'] ?></td>
                    <td><a href="admin.php?delete_user=<?= $u['id'] ?>" class="admin-link danger" onclick="return confirm('حذف المستخدم <?= htmlspecialchars($u['email']) ?>؟')"><i class="fas fa-trash"></i> حذف</a></td>
                </tr>
                <?php endforeach; ?>
            </table>
            </div>
        <?php endif; ?>
    </div>

    <!-- Channel sample -->
    <div class="section">
        <h2><i class="fas fa-tv"></i> عينة القنوات (أول 10)</h2>
        <div class="admin-table-wrap">
        <table>
            <tr><th>#</th><th>الاسم</th><th>التصنيف</th><th>الروابط</th><th>غلاف</th></tr>
            <?php foreach (array_slice($channels, 0, 100) as $ch):
            $cat = $ch['category'] ?? 'general';
            ?>
            <tr>
                <td style="color:#4a5a75"><?= $ch['id'] ?></td>
                <td><?= htmlspecialchars($ch['name']) ?></td>
                <td><span class="badge badge-<?= $cat ?>"><?= $catNames[$cat] ?? $cat ?></span></td>
                <td style="color:#7a8ba8;font-size:.75rem"><?= isset($ch['stream_urls']) ? count($ch['stream_urls']) : (isset($ch['stream_url']) ? 1 : 0) ?></td>
                <td style="font-size:.7rem;color:#4a5a75;max-width:200px;overflow:hidden;text-overflow:ellipsis"><?= htmlspecialchars(mb_substr($ch['cover_image'] ?? '', 0, 40)) ?></td>
            </tr>
            <?php endforeach; ?>
        </table>
        </div>
    </div>

    <div style="text-align:center;padding:30px 0;color:#4a5a75;font-size:.8rem">
        بت v5.0 &copy; <?= date('Y') ?> — <a href="logout.php" class="admin-link">خروج</a>
    </div>
</div>
</body>
</html>
