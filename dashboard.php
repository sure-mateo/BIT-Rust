<?php
require_once __DIR__ . '/config.php';
requireLogin();
$userId = getUserId();
$channels = getChannels();
$channelsById = [];
foreach ($channels as $ch) $channelsById[$ch['id']] = $ch;

$statusMessage = '';
$statusError = '';

// Handle stream source save
if ($_SERVER['REQUEST_METHOD'] === 'POST' && isset($_POST['save_stream_source'])) {
    $sourceUrl = trim($_POST['stream_source_url'] ?? '');
    if (empty($sourceUrl)) {
        setUserStreamSource($userId, '');
        $statusMessage = 'تم إزالة مصدر البث من حسابك بنجاح.';
    } else {
        $testResult = UserStremioProvider::testManifest($sourceUrl);
        if ($testResult['valid']) {
            setUserStreamSource($userId, $sourceUrl);
            $statusMessage = 'تم حفظ وربط مصدر البث بنجاح: ' . htmlspecialchars($testResult['name']) . ' (v' . htmlspecialchars($testResult['version']) . ')';
        } else {
            // Still save if user insists or warn
            setUserStreamSource($userId, $sourceUrl);
            $statusError = 'تم حفظ الرابط، ولكن تعذر التحقق منه: ' . ($testResult['error'] ?? 'تأكد من صحة الرابط');
        }
    }
}

// Handle delete source
if (isset($_GET['action']) && $_GET['action'] === 'delete_source') {
    setUserStreamSource($userId, '');
    header('Location: dashboard.php?tab=stream-source');
    exit;
}

// Handle playlist creation
$playlistError = '';
if ($_SERVER['REQUEST_METHOD'] === 'POST' && isset($_POST['create_playlist'])) {
    $name = trim($_POST['name'] ?? '');
    if (empty($name)) {
        $playlistError = 'الرجاء إدخال اسم القائمة';
    } else {
        createPlaylist($userId, $name);
        header('Location: dashboard.php?tab=playlists');
        exit;
    }
}
if (isset($_GET['delete_playlist'])) {
    deletePlaylist((int)$_GET['delete_playlist'], $userId);
    header('Location: dashboard.php?tab=playlists');
    exit;
}

// Handle delete VOD progress item
if (isset($_GET['delete_vod'])) {
    deleteWatchProgressItem($userId, (int)$_GET['delete_vod']);
    header('Location: dashboard.php?tab=vod-history');
    exit;
}

// Handle clear all VOD history
if ($_SERVER['REQUEST_METHOD'] === 'POST' && isset($_POST['clear_all_vod'])) {
    clearAllWatchProgress($userId);
    header('Location: dashboard.php?tab=vod-history');
    exit;
}

// Get user data
$userSourceUrl = getUserStreamSource($userId);
$vodHistory = getUserWatchHistoryVod($userId, 60);
$favIds = getFavorites($userId);
$playlists = getPlaylists($userId);
$history = getWatchHistory($userId, 20);

// Helper for format time
function formatDuration($seconds) {
    if (!$seconds || $seconds <= 0) return '0 دقيقة';
    $m = floor($seconds / 60);
    $h = floor($m / 60);
    $mRem = $m % 60;
    if ($h > 0) {
        return "{$h} س و {$mRem} د";
    }
    return "{$m} دقيقة";
}
?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
    <title>لوحة التحكم والحساب - بت Live</title>
    <link rel="icon" type="image/png" href="assets/images/logo.png">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@300;400;600;700;800;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    <link rel="stylesheet" href="assets/css/style.css?v=5.2">
    <style>
        .source-guide-card {
            background: rgba(255, 255, 255, 0.03);
            border: 1px solid rgba(255, 255, 255, 0.08);
            border-radius: 16px;
            padding: 20px;
            margin-bottom: 24px;
        }
        .source-guide-step {
            display: flex;
            align-items: flex-start;
            gap: 14px;
            margin-bottom: 16px;
        }
        .step-num {
            width: 32px;
            height: 32px;
            border-radius: 50%;
            background: var(--accent);
            color: #040d1a;
            font-weight: 800;
            display: flex;
            align-items: center;
            justify-content: center;
            flex-shrink: 0;
            font-size: 0.95rem;
        }
        .step-content {
            flex: 1;
        }
        .step-content h4 {
            font-size: 0.95rem;
            font-weight: 700;
            margin-bottom: 4px;
            color: #fff;
        }
        .step-content p {
            font-size: 0.85rem;
            color: var(--text2);
            line-height: 1.5;
            margin: 0;
        }
        .step-link-btn {
            display: inline-flex;
            align-items: center;
            gap: 6px;
            background: rgba(0, 191, 255, 0.12);
            color: var(--accent);
            border: 1px solid rgba(0, 191, 255, 0.3);
            padding: 6px 14px;
            border-radius: 8px;
            text-decoration: none;
            font-size: 0.82rem;
            font-weight: 700;
            margin-top: 6px;
            transition: all 0.2s;
        }
        .step-link-btn:hover {
            background: var(--accent);
            color: #040d1a;
        }
        .source-input-group {
            display: flex;
            gap: 10px;
            margin-top: 14px;
            flex-wrap: wrap;
        }
        .source-input {
            flex: 1;
            min-width: 280px;
            background: rgba(10, 12, 18, 0.85);
            border: 1px solid var(--border);
            color: #fff;
            padding: 12px 16px;
            border-radius: 12px;
            font-family: inherit;
            font-size: 0.9rem;
            direction: ltr;
            text-align: left;
        }
        .source-input:focus {
            outline: none;
            border-color: var(--accent);
            box-shadow: 0 0 14px rgba(0, 191, 255, 0.25);
        }
        .source-status-badge {
            display: inline-flex;
            align-items: center;
            gap: 6px;
            padding: 4px 12px;
            border-radius: 20px;
            font-size: 0.8rem;
            font-weight: 700;
        }
        .status-badge-active {
            background: rgba(34, 197, 94, 0.15);
            color: #22c55e;
            border: 1px solid rgba(34, 197, 94, 0.3);
        }
        .status-badge-inactive {
            background: rgba(239, 68, 68, 0.15);
            color: #ef4444;
            border: 1px solid rgba(239, 68, 68, 0.3);
        }
        /* VOD History Cards */
        .vod-history-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
            gap: 16px;
        }
        .vod-history-card {
            background: var(--card);
            border: 1px solid var(--border);
            border-radius: 14px;
            overflow: hidden;
            display: flex;
            flex-direction: column;
            position: relative;
            transition: transform 0.25s, border-color 0.25s;
        }
        .vod-history-card:hover {
            transform: translateY(-4px);
            border-color: rgba(0, 191, 255, 0.35);
        }
        .vod-history-thumb {
            position: relative;
            width: 100%;
            height: 140px;
            background: #090b10;
            overflow: hidden;
        }
        .vod-history-thumb img {
            width: 100%;
            height: 100%;
            object-fit: cover;
        }
        .vod-history-thumb-placeholder {
            width: 100%;
            height: 100%;
            display: flex;
            align-items: center;
            justify-content: center;
            color: var(--text2);
            font-size: 2.2rem;
        }
        .vod-badge {
            position: absolute;
            top: 10px;
            right: 10px;
            background: rgba(0, 0, 0, 0.75);
            backdrop-filter: blur(8px);
            color: var(--accent);
            padding: 3px 8px;
            border-radius: 6px;
            font-size: 0.72rem;
            font-weight: 700;
        }
        .vod-progress-bar-wrap {
            position: absolute;
            bottom: 0;
            left: 0;
            right: 0;
            height: 4px;
            background: rgba(255, 255, 255, 0.15);
        }
        .vod-progress-fill {
            height: 100%;
            background: var(--accent);
            transition: width 0.3s;
        }
        .vod-history-body {
            padding: 14px;
            flex: 1;
            display: flex;
            flex-direction: column;
        }
        .vod-history-body h4 {
            font-size: 0.92rem;
            font-weight: 700;
            margin-bottom: 4px;
            white-space: nowrap;
            overflow: hidden;
            text-overflow: ellipsis;
        }
        .vod-history-sub {
            font-size: 0.78rem;
            color: var(--text2);
            margin-bottom: 10px;
        }
        .vod-meta-row {
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-size: 0.75rem;
            color: var(--text2);
            margin-top: auto;
            padding-top: 8px;
            border-top: 1px solid rgba(255, 255, 255, 0.05);
        }
        .vod-pct-badge {
            color: var(--accent);
            font-weight: 700;
        }
        .vod-card-actions {
            display: flex;
            gap: 8px;
            margin-top: 10px;
        }
        .vod-resume-btn {
            flex: 1;
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 6px;
            background: var(--accent);
            color: #040d1a;
            padding: 8px 12px;
            border-radius: 8px;
            text-decoration: none;
            font-size: 0.8rem;
            font-weight: 800;
            transition: opacity 0.2s;
        }
        .vod-resume-btn:hover {
            opacity: 0.9;
        }
        .vod-del-btn {
            background: rgba(239, 68, 68, 0.1);
            color: #ef4444;
            border: 1px solid rgba(239, 68, 68, 0.2);
            border-radius: 8px;
            padding: 8px 12px;
            display: flex;
            align-items: center;
            justify-content: center;
            text-decoration: none;
            font-size: 0.85rem;
        }
        .vod-del-btn:hover {
            background: #ef4444;
            color: #fff;
        }
        .alert-box {
            padding: 12px 18px;
            border-radius: 12px;
            margin-bottom: 18px;
            font-size: 0.9rem;
            display: flex;
            align-items: center;
            gap: 10px;
        }
        .alert-success {
            background: rgba(34, 197, 94, 0.15);
            border: 1px solid rgba(34, 197, 94, 0.3);
            color: #4ade80;
        }
        .alert-error {
            background: rgba(239, 68, 68, 0.15);
            border: 1px solid rgba(239, 68, 68, 0.3);
            color: #f87171;
        }
    </style>
</head>
<body>
    <header class="main-header">
        <div class="header-content">
            <div class="logo-section">
                <img src="assets/images/logo.png" alt="بت" class="site-logo">
                <span class="logo-desc">Cinema & Live OS</span>
            </div>
            <nav class="main-nav">
                <a href="index.php"><i class="fas fa-home"></i> الرئيسية</a>
                <a href="dashboard.php" class="active"><i class="fas fa-user-circle"></i> حسابي</a>
                <a href="logout.php"><i class="fas fa-sign-out-alt"></i> خروج</a>
            </nav>
        </div>
    </header>

    <section class="dashboard-section">
        <div class="dashboard-header">
            <div class="dashboard-avatar"><i class="fas fa-user-circle"></i></div>
            <h1><?= htmlspecialchars(getUserEmail()) ?></h1>
            <p>مرحباً بك في لوحة تحكم حسابك وإعدادات البث والمشاهدة</p>
        </div>

        <?php if (!empty($statusMessage)): ?>
            <div class="alert-box alert-success"><i class="fas fa-check-circle"></i> <?= htmlspecialchars($statusMessage) ?></div>
        <?php endif; ?>
        <?php if (!empty($statusError)): ?>
            <div class="alert-box alert-error"><i class="fas fa-exclamation-triangle"></i> <?= htmlspecialchars($statusError) ?></div>
        <?php endif; ?>

        <!-- === STATS === -->
        <div class="dashboard-stats">
            <div class="dash-stat">
                <i class="fas fa-plug" style="color: <?= !empty($userSourceUrl) ? '#22c55e' : '#ef4444' ?>;"></i>
                <span style="font-size:1.1rem;"><?= !empty($userSourceUrl) ? 'مفعّل 🟢' : 'غير مضبوط 🔴' ?></span>
                <small>مصدر الأفلام والمسلسلات</small>
            </div>
            <div class="dash-stat">
                <i class="fas fa-film"></i>
                <span><?= count($vodHistory) ?></span>
                <small>مسلسلات وأفلام تابعتها</small>
            </div>
            <div class="dash-stat">
                <i class="fas fa-heart"></i>
                <span><?= count($favIds) ?></span>
                <small>القنوات المفضلة</small>
            </div>
            <div class="dash-stat">
                <i class="fas fa-list"></i>
                <span><?= count($playlists) ?></span>
                <small>قوائم التشغيل</small>
            </div>
        </div>

        <!-- === SECTIONS TABS === -->
        <div class="dash-tabs" id="dashTabs">
            <button class="dash-tab active" data-tab="stream-source"><i class="fas fa-plug"></i> مصدر الأفلام والمسلسلات</button>
            <button class="dash-tab" data-tab="vod-history"><i class="fas fa-clapperboard"></i> سجل المسلسلات والأفلام</button>
            <button class="dash-tab" data-tab="favorites"><i class="fas fa-heart"></i> القنوات المفضلة</button>
            <button class="dash-tab" data-tab="playlists"><i class="fas fa-list"></i> القوائم</button>
            <button class="dash-tab" data-tab="history"><i class="fas fa-tv"></i> سجل القنوات</button>
        </div>

        <!-- =========================================================
             PANEL 1: مصدر الأفلام والمسلسلات (Stremio / Torrentio Source)
             ========================================================= -->
        <div class="dash-panel active" id="panel-stream-source">
            <div class="dash-panel-header">
                <h2>
                    <i class="fas fa-satellite-dish" style="color:var(--accent);"></i>
                    مصدر تشغيل الأفلام والمسلسلات الخاص بك
                </h2>
                <div>
                    <?php if (!empty($userSourceUrl)): ?>
                        <span class="source-status-badge status-badge-active"><i class="fas fa-check-circle"></i> المصدر متصل ومربوط بحسابك</span>
                    <?php else: ?>
                        <span class="source-status-badge status-badge-inactive"><i class="fas fa-exclamation-circle"></i> لم يتم إضافة مصدر بعد</span>
                    <?php endif; ?>
                </div>
            </div>

            <!-- Visual Instructions Guide -->
            <div class="source-guide-card">
                <h3 style="font-size:1.05rem; font-weight:800; margin-bottom:14px; color:var(--accent); display:flex; align-items:center; gap:8px;">
                    <i class="fas fa-book-open"></i>
                    كيفية إضافة وربط مصدرك الخاص خطوة بخطوة:
                </h3>

                <div class="source-guide-step">
                    <div class="step-num">1</div>
                    <div class="step-content">
                        <h4>الدخول إلى موقع إضافة Torrentio الرسمية</h4>
                        <p>ادخل إلى صفحة إضافة Torrentio المخصصة لـ Stremio:</p>
                        <a href="https://stremio-addons.net/addons/torrentio" target="_blank" rel="noopener" class="step-link-btn">
                            <i class="fas fa-external-link-alt"></i> stremio-addons.net/addons/torrentio
                        </a>
                    </div>
                </div>

                <div class="source-guide-step">
                    <div class="step-num">2</div>
                    <div class="step-content">
                        <h4>تخصيص الإعدادات ومزود Debrid (اختياري)</h4>
                        <p>اختر إعدادات الجودة ومصادر التورنت التي تفضلها. إذا كان لديك حساب في Real-Debrid أو AllDebrid أو Premiumize، اختره وضع المفتاح (API Key) لتشغيل روابط مباشرة فائقة السرعة بدون تقطيع.</p>
                    </div>
                </div>

                <div class="source-guide-step">
                    <div class="step-num">3</div>
                    <div class="step-content">
                        <h4>نسخ رابط المانيفست (Copy manifest URL)</h4>
                        <p>في أسفل الصفحة، اضغط على <strong>السهم الموجود بجانب كلمة INSTALL</strong> (أو كليك يمين)، ثم اختر <strong>Copy manifest url</strong> (نسخ عنوان الرابط).</p>
                    </div>
                </div>

                <div class="source-guide-step">
                    <div class="step-num">4</div>
                    <div class="step-content">
                        <h4>لصق الرابط وحفظه في حسابك</h4>
                        <p>الصق الرابط المنسوخ في الحقل أدناه واضغط <strong>حفظ المصدر</strong>. سيبقى الرابط محفوظاً في حسابك أينما سجلت دخولك!</p>
                    </div>
                </div>
            </div>

            <!-- Form to save/update manifest URL -->
            <div class="source-guide-card" style="background: rgba(0, 191, 255, 0.04); border-color: rgba(0, 191, 255, 0.2);">
                <form method="post">
                    <label style="font-weight:700; font-size:0.95rem; display:block; margin-bottom:8px;">
                        رابط المانيفست (Manifest URL):
                    </label>
                    <div class="source-input-group">
                        <input type="url" name="stream_source_url" id="streamSourceInput" class="source-input" 
                               placeholder="https://torrentio.strem.fun/.../manifest.json" 
                               value="<?= htmlspecialchars($userSourceUrl) ?>">
                        <button type="submit" name="save_stream_source" class="dash-btn" style="padding: 10px 24px;">
                            <i class="fas fa-save"></i> حفظ المصدر
                        </button>
                        <button type="button" id="testSourceBtn" class="dash-btn dash-btn-secondary" style="padding: 10px 18px;">
                            <i class="fas fa-vial"></i> اختبار الاتصال
                        </button>
                        <?php if (!empty($userSourceUrl)): ?>
                            <a href="?action=delete_source" onclick="return confirm('هل أنت متأكد من رغبتك في حذف المصدر من حسابك؟')" class="dash-btn dash-btn-secondary" style="color:#ef4444; border-color:rgba(239,68,68,0.3);">
                                <i class="fas fa-trash"></i> حذف
                            </a>
                        <?php endif; ?>
                    </div>
                </form>

                <!-- Test result status banner -->
                <div id="testStatusBox" style="display:none; margin-top:14px; padding:12px; border-radius:10px; font-size:0.88rem;"></div>

                <p style="margin-top:12px; font-size:0.8rem; color:var(--text2); display:flex; align-items:center; gap:6px;">
                    <i class="fas fa-shield-alt" style="color:var(--accent);"></i>
                    <span>ملاحظة: الرابط مرتبط بحسابك ومحمي، ولن تحتاج لإعداده في كل مرة تسجل فيها الدخول.</span>
                </p>
            </div>
        </div>

        <!-- =========================================================
             PANEL 2: سجل مشاهدة المسلسلات والأفلام (VOD History & Progress)
             ========================================================= -->
        <div class="dash-panel" id="panel-vod-history">
            <div class="dash-panel-header">
                <h2>
                    <i class="fas fa-history" style="color:var(--accent);"></i>
                    سجل المسلسلات والأفلام وكم كملت منها (<?= count($vodHistory) ?>)
                </h2>
                <?php if (!empty($vodHistory)): ?>
                <form method="post" style="display:inline;" onsubmit="return confirm('هل تريد مسح كل سجل مشاهدات الأفلام والمسلسلات؟')">
                    <button type="submit" name="clear_all_vod" class="dash-btn dash-btn-secondary" style="color:#ef4444; border-color:rgba(239,68,68,0.3); font-size:0.8rem;">
                        <i class="fas fa-trash-alt"></i> مسح السجل بالكامل
                    </button>
                </form>
                <?php endif; ?>
            </div>

            <?php if (empty($vodHistory)): ?>
                <div class="empty-state">
                    <i class="fas fa-clapperboard fa-3x" style="color:var(--text2); margin-bottom:12px;"></i>
                    <p>لم تشاهد أي فيلم أو مسلسل بعد</p>
                    <a href="index.php" class="dash-btn"><i class="fas fa-play"></i> ابدأ المشاهدة الآن</a>
                </div>
            <?php else: ?>
                <div class="vod-history-grid">
                    <?php foreach ($vodHistory as $item): 
                        $pct = ($item['duration'] > 0) ? min(100, round(($item['current_time'] / $item['duration']) * 100)) : 0;
                        $playUrl = "player.php?type=" . urlencode($item['media_type']) . "&id=" . (int)$item['tmdb_id'] . "&season=" . (int)$item['season'] . "&episode=" . (int)$item['episode'];
                        $isCompleted = ($pct >= 95);
                    ?>
                    <div class="vod-history-card">
                        <div class="vod-history-thumb">
                            <?php if (!empty($item['poster'])): ?>
                                <img src="<?= htmlspecialchars($item['poster']) ?>" alt="<?= htmlspecialchars($item['title']) ?>" loading="lazy">
                            <?php else: ?>
                                <div class="vod-history-thumb-placeholder">
                                    <i class="fas fa-film"></i>
                                </div>
                            <?php endif; ?>
                            <span class="vod-badge">
                                <?= $item['media_type'] === 'movie' ? 'فيلم' : "الموسم {$item['season']} • الحلقة {$item['episode']}" ?>
                            </span>
                            <div class="vod-progress-bar-wrap">
                                <div class="vod-progress-fill" style="width: <?= $pct ?>%; background: <?= $isCompleted ? '#22c55e' : 'var(--accent)' ?>;"></div>
                            </div>
                        </div>

                        <div class="vod-history-body">
                            <h4 title="<?= htmlspecialchars($item['title']) ?>"><?= htmlspecialchars($item['title']) ?></h4>
                            <div class="vod-history-sub">
                                <?php if ($item['media_type'] === 'series'): ?>
                                    <span>الحلقة <?= (int)$item['episode'] ?><?= !empty($item['episode_title']) ? ': ' . htmlspecialchars($item['episode_title']) : '' ?></span>
                                <?php else: ?>
                                    <span>فيلم سينمائي</span>
                                <?php endif; ?>
                            </div>

                            <div class="vod-meta-row">
                                <span class="vod-pct-badge" style="color: <?= $isCompleted ? '#22c55e' : 'var(--accent)' ?>;">
                                    <?= $isCompleted ? '<i class="fas fa-check-double"></i> مكتمل بالكامل' : "{$pct}% مكتمل" ?>
                                </span>
                                <span><?= formatDuration($item['current_time']) ?> / <?= formatDuration($item['duration']) ?></span>
                            </div>

                            <div class="vod-meta-row" style="border:none; padding-top:4px; font-size:0.7rem;">
                                <span><i class="far fa-clock"></i> <?= date('Y-m-d H:i', strtotime($item['updated_at'])) ?></span>
                            </div>

                            <div class="vod-card-actions">
                                <a href="<?= $playUrl ?>" class="vod-resume-btn">
                                    <i class="fas fa-play"></i>
                                    <span><?= $isCompleted ? 'إعادة المشاهدة' : 'متابعة المشاهدة' ?></span>
                                </a>
                                <a href="?delete_vod=<?= (int)$item['id'] ?>" class="vod-del-btn" title="حذف من السجل" onclick="return confirm('حذف هذا العنصر من سجلك؟')">
                                    <i class="fas fa-trash"></i>
                                </a>
                            </div>
                        </div>
                    </div>
                    <?php endforeach; ?>
                </div>
            <?php endif; ?>
        </div>

        <!-- =========================================================
             PANEL 3: المفضلة (FAVORITES)
             ========================================================= -->
        <div class="dash-panel" id="panel-favorites">
            <div class="dash-panel-header">
                <h2><i class="fas fa-heart"></i> قنواتك المفضلة</h2>
            </div>
            <?php if (empty($favIds)): ?>
                <div class="empty-state"><i class="fas fa-heart fa-3x"></i><p>لا توجد قنوات مفضلة بعد</p><a href="index.php" class="dash-btn">تصفح القنوات</a></div>
            <?php else: ?>
            <div class="channels-grid">
                <?php foreach ($favIds as $cid): $ch = $channelsById[$cid] ?? null; if (!$ch) continue; ?>
                <a href="player.php?token=<?= generateToken($ch['id'], 0) ?>" class="channel-card">
                    <div class="channel-card-image">
                        <?php if (!empty($ch['cover_image'])): ?>
                        <img src="<?= htmlspecialchars($ch['cover_image']) ?>" alt="<?= htmlspecialchars($ch['name']) ?>" loading="lazy">
                        <?php else: ?>
                        <div class="channel-card-placeholder"><i class="fas fa-tv"></i></div>
                        <?php endif; ?>
                        <div class="channel-card-overlay"><span class="play-btn"><i class="fas fa-play"></i> مشاهدة</span></div>
                        <div class="live-badge"><i class="fas fa-circle"></i> مباشر</div>
                    </div>
                    <div class="channel-card-body"><h3><?= htmlspecialchars($ch['name']) ?></h3></div>
                </a>
                <?php endforeach; ?>
            </div>
            <?php endif; ?>
        </div>

        <!-- =========================================================
             PANEL 4: القوائم (PLAYLISTS)
             ========================================================= -->
        <div class="dash-panel" id="panel-playlists">
            <div class="dash-panel-header">
                <h2><i class="fas fa-list"></i> قوائم التشغيل</h2>
                <button class="dash-btn" id="showNewPlaylist"><i class="fas fa-plus"></i> قائمة جديدة</button>
            </div>

            <div class="new-playlist-form" id="newPlaylistForm" style="display:none">
                <form method="post">
                    <input type="text" name="name" placeholder="اسم القائمة" required maxlength="50">
                    <button type="submit" name="create_playlist" class="dash-btn"><i class="fas fa-check"></i> إنشاء</button>
                    <button type="button" class="dash-btn dash-btn-secondary" id="cancelNewPlaylist">إلغاء</button>
                </form>
                <?php if ($playlistError): ?><div class="auth-error" style="margin-top:8px"><?= htmlspecialchars($playlistError) ?></div><?php endif; ?>
            </div>

            <?php if (empty($playlists)): ?>
                <div class="empty-state"><i class="fas fa-list fa-3x"></i><p>لا توجد قوائم تشغيل بعد</p></div>
            <?php else: ?>
            <div class="playlists-grid">
                <?php foreach ($playlists as $pl): ?>
                <div class="playlist-card" data-id="<?= $pl['id'] ?>">
                    <div class="playlist-card-top">
                        <div class="playlist-icon"><i class="fas fa-list"></i></div>
                        <h3><?= htmlspecialchars($pl['name']) ?></h3>
                        <span class="playlist-count"><?= $pl['channel_count'] ?> قناة</span>
                    </div>
                    <div class="playlist-card-actions">
                        <button class="playlist-view-btn" onclick="var f=this.closest('.playlist-card').querySelector('.playlist-channel-item');if(f)location.href=f.href"><i class="fas fa-play"></i> أول قناة</button>
                        <a href="?delete_playlist=<?= $pl['id'] ?>" class="playlist-del-btn" onclick="return confirm('حذف القائمة؟')"><i class="fas fa-trash"></i></a>
                    </div>
                    <?php
                    $pChannels = getPlaylistChannels($pl['id'], $userId);
                    if (!empty($pChannels)): ?>
                    <div class="playlist-channels">
                        <?php foreach (array_slice($pChannels, 0, 5) as $pc): $ch = $channelsById[$pc['channel_id']] ?? null; if (!$ch) continue; ?>
                        <a href="player.php?token=<?= generateToken($ch['id'], 0) ?>" class="playlist-channel-item">
                            <span class="pl-ch-name"><?= htmlspecialchars($ch['name']) ?></span>
                            <i class="fas fa-play"></i>
                        </a>
                        <?php endforeach; ?>
                        <?php if (count($pChannels) > 5): ?>
                        <div class="pl-more">+<?= count($pChannels) - 5 ?> قنوات أخرى</div>
                        <?php endif; ?>
                    </div>
                    <?php endif; ?>
                </div>
                <?php endforeach; ?>
            </div>
            <?php endif; ?>
        </div>

        <!-- =========================================================
             PANEL 5: سجل القنوات (CHANNELS HISTORY)
             ========================================================= -->
        <div class="dash-panel" id="panel-history">
            <div class="dash-panel-header">
                <h2><i class="fas fa-tv"></i> آخر القنوات المباشرة التي شاهدتها</h2>
            </div>
            <?php if (empty($history)): ?>
                <div class="empty-state"><i class="fas fa-tv fa-3x"></i><p>لم تشاهد أي قناة بعد</p><a href="index.php" class="dash-btn">ابدأ المشاهدة</a></div>
            <?php else: ?>
            <div class="history-list">
                <?php foreach ($history as $h): $ch = $channelsById[$h['channel_id']] ?? null; if (!$ch) continue; ?>
                <a href="player.php?token=<?= generateToken($ch['id'], 0) ?>" class="history-item">
                    <div class="history-thumb">
                        <?php if (!empty($ch['cover_image'])): ?>
                        <img src="<?= htmlspecialchars($ch['cover_image']) ?>" alt="<?= htmlspecialchars($ch['name']) ?>" loading="lazy">
                        <?php else: ?>
                        <div class="history-thumb-placeholder"><i class="fas fa-tv"></i></div>
                        <?php endif; ?>
                    </div>
                    <div class="history-info">
                        <h4><?= htmlspecialchars($ch['name']) ?></h4>
                        <span><?= date('Y-m-d H:i', strtotime($h['watched_at'])) ?></span>
                    </div>
                    <i class="fas fa-play history-play-icon"></i>
                </a>
                <?php endforeach; ?>
            </div>
            <?php endif; ?>
        </div>
    </section>

    <footer class="main-footer">
        <div class="footer-content">
            <div class="footer-brand">
                <img src="assets/images/logo.png" alt="بت" class="footer-logo">
                <p>بت Live &copy; <?= date('Y') ?></p>
            </div>
            <div class="footer-links">
                <span><i class="fas fa-shield-alt"></i> آمن ومشفر</span>
            </div>
        </div>
    </footer>

    <script>
    document.addEventListener('DOMContentLoaded', function() {
        var tabs = document.querySelectorAll('.dash-tab');
        
        function activateTab(tabName) {
            tabs.forEach(function(x) { x.classList.remove('active'); });
            document.querySelectorAll('.dash-panel').forEach(function(p) { p.classList.remove('active'); });
            var targetBtn = document.querySelector('.dash-tab[data-tab="' + tabName + '"]');
            var targetPanel = document.getElementById('panel-' + tabName);
            if (targetBtn && targetPanel) {
                targetBtn.classList.add('active');
                targetPanel.classList.add('active');
            }
        }

        tabs.forEach(function(t) {
            t.addEventListener('click', function() {
                var tabName = this.dataset.tab;
                activateTab(tabName);
                if (history.replaceState) {
                    history.replaceState(null, null, '?tab=' + encodeURIComponent(tabName));
                }
            });
        });

        // Check URL params for active tab
        var urlParams = new URLSearchParams(window.location.search);
        var initialTab = urlParams.get('tab');
        if (initialTab && document.getElementById('panel-' + initialTab)) {
            activateTab(initialTab);
        }

        var showBtn = document.getElementById('showNewPlaylist');
        var form = document.getElementById('newPlaylistForm');
        var cancelBtn = document.getElementById('cancelNewPlaylist');
        if (showBtn && form) {
            showBtn.addEventListener('click', function() { form.style.display = 'block'; this.style.display = 'none'; });
            cancelBtn.addEventListener('click', function() { form.style.display = 'none'; showBtn.style.display = 'inline-flex'; });
        }

        // Test Source connection via AJAX
        var testBtn = document.getElementById('testSourceBtn');
        var sourceInput = document.getElementById('streamSourceInput');
        var testBox = document.getElementById('testStatusBox');

        if (testBtn && sourceInput && testBox) {
            testBtn.addEventListener('click', function() {
                var url = sourceInput.value.trim();
                if (!url) {
                    testBox.style.display = 'block';
                    testBox.className = 'alert-box alert-error';
                    testBox.innerHTML = '<i class="fas fa-exclamation-circle"></i> يرجى إدخال رابط المانيفست أولاً للاختبار';
                    return;
                }
                testBtn.disabled = true;
                testBtn.innerHTML = '<i class="fas fa-spinner fa-spin"></i> جاري الاختبار...';
                testBox.style.display = 'block';
                testBox.className = 'alert-box';
                testBox.style.background = 'rgba(255,255,255,0.06)';
                testBox.style.color = '#fff';
                testBox.innerHTML = '<i class="fas fa-circle-notch fa-spin"></i> جاري الاتصال بالمانيفست والتحقق من الاستجابة...';

                var xhr = new XMLHttpRequest();
                xhr.open('POST', 'api.php?action=test_source', true);
                xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
                xhr.onload = function() {
                    testBtn.disabled = false;
                    testBtn.innerHTML = '<i class="fas fa-vial"></i> اختبار الاتصال';
                    try {
                        var res = JSON.parse(xhr.responseText);
                        if (res.success && res.data) {
                            testBox.className = 'alert-box alert-success';
                            testBox.innerHTML = '<i class="fas fa-check-circle"></i> <strong>الاتصال ناجح!</strong> الإضافة: ' + (res.data.name || 'Torrentio') + ' (الإصدار: ' + (res.data.version || '1.0') + ') جاهزة للعمل ومطابقة لبروتوكول Stremio.';
                        } else {
                            testBox.className = 'alert-box alert-error';
                            testBox.innerHTML = '<i class="fas fa-times-circle"></i> <strong>فشل الاتصال:</strong> ' + (res.error || (res.data && res.data.error) || 'تعذر الوصول للرابط أو أنه ليس رابط Stremio صالح.');
                        }
                    } catch (e) {
                        testBox.className = 'alert-box alert-error';
                        testBox.innerHTML = '<i class="fas fa-times-circle"></i> حدث خطأ أثناء فحص الرابط.';
                    }
                };
                xhr.onerror = function() {
                    testBtn.disabled = false;
                    testBtn.innerHTML = '<i class="fas fa-vial"></i> اختبار الاتصال';
                    testBox.className = 'alert-box alert-error';
                    testBox.innerHTML = '<i class="fas fa-times-circle"></i> تعذر إرسال طلب الاختبار.';
                };
                xhr.send('source_url=' + encodeURIComponent(url));
            });
        }
    });
    </script>
</body>
</html>
