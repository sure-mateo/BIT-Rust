<?php
require_once __DIR__ . '/config.php';

$mediaType = $_GET['type'] ?? '';
$isVOD = ($mediaType === 'movie' || $mediaType === 'series');
$supportedLanguages = ['ar', 'en', 'fr', 'es', 'de', 'tr'];
$playerLang = $_GET['lang'] ?? 'ar';
if (!in_array($playerLang, $supportedLanguages, true)) $playerLang = 'ar';
$liveStreams = [];

$playerCopy = [
    'ar' => ['back'=>'رجوع','favorite'=>'المفضلة / قائمة المشاهدة','favoriteAdded'=>'أُضيف إلى المفضلة','favoriteRemoved'=>'أُزيل من المفضلة','live'=>'بث مباشر LIVE','seasonEpisode'=>'الموسم %d • الحلقة %d','movie'=>'فيلم','series'=>'مسلسل','loading'=>'جاري الاتصال بمصادر البث...','play'=>'تشغيل','pause'=>'إيقاف','tapToPlay'=>'اضغط تشغيل لبدء الفيديو.','openExternal'=>'فتح المصدر خارج التطبيق','servers'=>'مصادر البث','quality'=>'الجودة','subtitles'=>'الترجمة','episodes'=>'الحلقات','nextEpisode'=>'الحلقة التالية','fullscreen'=>'ملء الشاشة','chooseServer'=>'اختر مصدر البث','chooseQuality'=>'اختر الجودة المتاحة','chooseSubtitle'=>'اختر الترجمة','subtitleOff'=>'إيقاف الترجمة','noSubtitles'=>'لا توجد ترجمات لهذا المصدر.','loadingEpisodes'=>'جاري تحميل الحلقات...','noEpisodes'=>'لا توجد حلقات متاحة لهذا الموسم.','sourceLoading'=>'جاري فتح المصدر...','sourceLoaded'=>'تم فتح صفحة المصدر. ابدأ التشغيل من داخلها.','sourceTimeout'=>'لم يؤكد المصدر بدء التشغيل. جرّب مصدراً آخر.','sourceFailed'=>'تعذّر فتح المصدر. جرّب مصدراً آخر.','noSources'=>'لا توجد مصادر تشغيل متاحة حالياً.','unplayable'=>'هذا المصدر لا يوفّر رابط تشغيل مباشر.','streamError'=>'تعذّر تشغيل البث. جرّب مصدراً آخر.','availableQuality'=>'تلقائي','liveSource'=>'مسار احتياطي'],
    'en' => ['back'=>'Back','favorite'=>'Favorites / Watchlist','favoriteAdded'=>'Added to favorites','favoriteRemoved'=>'Removed from favorites','live'=>'LIVE','seasonEpisode'=>'Season %d • Episode %d','movie'=>'Movie','series'=>'Series','loading'=>'Connecting to sources…','play'=>'Play','pause'=>'Pause','tapToPlay'=>'Press play to start the video.','openExternal'=>'Open source externally','servers'=>'Sources','quality'=>'Quality','subtitles'=>'Subtitles','episodes'=>'Episodes','nextEpisode'=>'Next episode','fullscreen'=>'Fullscreen','chooseServer'=>'Choose a source','chooseQuality'=>'Choose available quality','chooseSubtitle'=>'Choose subtitles','subtitleOff'=>'Subtitles off','noSubtitles'=>'No subtitles are available for this source.','loadingEpisodes'=>'Loading episodes…','noEpisodes'=>'No episodes are available for this season.','sourceLoading'=>'Opening source…','sourceLoaded'=>'Source page opened. Start playback inside it.','sourceTimeout'=>'The source did not confirm playback. Try another source.','sourceFailed'=>'Could not open the source. Try another one.','noSources'=>'No playable sources are currently available.','unplayable'=>'This source has no direct playback URL.','streamError'=>'Playback failed. Try another source.','availableQuality'=>'Auto','liveSource'=>'Backup stream'],
    'fr' => ['back'=>'Retour','favorite'=>'Favoris / Ma liste','favoriteAdded'=>'Ajouté aux favoris','favoriteRemoved'=>'Retiré des favoris','live'=>'DIRECT','seasonEpisode'=>'Saison %d • Épisode %d','movie'=>'Film','series'=>'Série','loading'=>'Connexion aux sources…','play'=>'Lire','pause'=>'Pause','tapToPlay'=>'Appuyez sur Lecture pour démarrer la vidéo.','openExternal'=>'Ouvrir la source à l’extérieur','servers'=>'Sources','quality'=>'Qualité','subtitles'=>'Sous-titres','episodes'=>'Épisodes','nextEpisode'=>'Épisode suivant','fullscreen'=>'Plein écran','chooseServer'=>'Choisir une source','chooseQuality'=>'Choisir une qualité disponible','chooseSubtitle'=>'Choisir les sous-titres','subtitleOff'=>'Sous-titres désactivés','noSubtitles'=>'Aucun sous-titre disponible pour cette source.','loadingEpisodes'=>'Chargement des épisodes…','noEpisodes'=>'Aucun épisode disponible pour cette saison.','sourceLoading'=>'Ouverture de la source…','sourceLoaded'=>'Page source ouverte. Lancez la lecture depuis celle-ci.','sourceTimeout'=>'La source n’a pas confirmé la lecture. Essayez-en une autre.','sourceFailed'=>'Impossible d’ouvrir la source. Essayez-en une autre.','noSources'=>'Aucune source lisible n’est disponible.','unplayable'=>'Cette source ne fournit pas de lien direct.','streamError'=>'La lecture a échoué. Essayez une autre source.','availableQuality'=>'Auto','liveSource'=>'Flux de secours'],
    'es' => ['back'=>'Volver','favorite'=>'Favoritos / Mi lista','favoriteAdded'=>'Añadido a favoritos','favoriteRemoved'=>'Eliminado de favoritos','live'=>'EN DIRECTO','seasonEpisode'=>'Temporada %d • Episodio %d','movie'=>'Película','series'=>'Serie','loading'=>'Conectando con las fuentes…','play'=>'Reproducir','pause'=>'Pausa','tapToPlay'=>'Pulsa reproducir para iniciar el vídeo.','openExternal'=>'Abrir fuente externamente','servers'=>'Fuentes','quality'=>'Calidad','subtitles'=>'Subtítulos','episodes'=>'Episodios','nextEpisode'=>'Episodio siguiente','fullscreen'=>'Pantalla completa','chooseServer'=>'Elegir una fuente','chooseQuality'=>'Elegir calidad disponible','chooseSubtitle'=>'Elegir subtítulos','subtitleOff'=>'Subtítulos desactivados','noSubtitles'=>'No hay subtítulos disponibles para esta fuente.','loadingEpisodes'=>'Cargando episodios…','noEpisodes'=>'No hay episodios disponibles para esta temporada.','sourceLoading'=>'Abriendo la fuente…','sourceLoaded'=>'Página de la fuente abierta. Inicia la reproducción allí.','sourceTimeout'=>'La fuente no confirmó la reproducción. Prueba otra.','sourceFailed'=>'No se pudo abrir la fuente. Prueba otra.','noSources'=>'No hay fuentes reproducibles disponibles.','unplayable'=>'Esta fuente no ofrece un enlace directo.','streamError'=>'Error de reproducción. Prueba otra fuente.','availableQuality'=>'Auto','liveSource'=>'Flujo de respaldo'],
    'de' => ['back'=>'Zurück','favorite'=>'Favoriten / Merkliste','favoriteAdded'=>'Zu Favoriten hinzugefügt','favoriteRemoved'=>'Aus Favoriten entfernt','live'=>'LIVE','seasonEpisode'=>'Staffel %d • Folge %d','movie'=>'Film','series'=>'Serie','loading'=>'Quellen werden verbunden…','play'=>'Abspielen','pause'=>'Pause','tapToPlay'=>'Drücke auf Wiedergabe, um das Video zu starten.','openExternal'=>'Quelle extern öffnen','servers'=>'Quellen','quality'=>'Qualität','subtitles'=>'Untertitel','episodes'=>'Folgen','nextEpisode'=>'Nächste Folge','fullscreen'=>'Vollbild','chooseServer'=>'Quelle wählen','chooseQuality'=>'Verfügbare Qualität wählen','chooseSubtitle'=>'Untertitel wählen','subtitleOff'=>'Untertitel aus','noSubtitles'=>'Für diese Quelle sind keine Untertitel verfügbar.','loadingEpisodes'=>'Folgen werden geladen…','noEpisodes'=>'Für diese Staffel sind keine Folgen verfügbar.','sourceLoading'=>'Quelle wird geöffnet…','sourceLoaded'=>'Quellseite geöffnet. Starte die Wiedergabe dort.','sourceTimeout'=>'Die Quelle hat die Wiedergabe nicht bestätigt. Versuche eine andere.','sourceFailed'=>'Quelle konnte nicht geöffnet werden. Versuche eine andere.','noSources'=>'Keine abspielbaren Quellen verfügbar.','unplayable'=>'Diese Quelle bietet keinen direkten Wiedergabelink.','streamError'=>'Wiedergabe fehlgeschlagen. Versuche eine andere Quelle.','availableQuality'=>'Auto','liveSource'=>'Ersatzstream'],
    'tr' => ['back'=>'Geri','favorite'=>'Favoriler / İzleme listesi','favoriteAdded'=>'Favorilere eklendi','favoriteRemoved'=>'Favorilerden çıkarıldı','live'=>'CANLI','seasonEpisode'=>'Sezon %d • Bölüm %d','movie'=>'Film','series'=>'Dizi','loading'=>'Kaynaklara bağlanılıyor…','play'=>'Oynat','pause'=>'Duraklat','tapToPlay'=>'Videoyu başlatmak için oynat düğmesine basın.','openExternal'=>'Kaynağı dışarıda aç','servers'=>'Kaynaklar','quality'=>'Kalite','subtitles'=>'Altyazılar','episodes'=>'Bölümler','nextEpisode'=>'Sonraki bölüm','fullscreen'=>'Tam ekran','chooseServer'=>'Kaynak seç','chooseQuality'=>'Mevcut kaliteyi seç','chooseSubtitle'=>'Altyazı seç','subtitleOff'=>'Altyazılar kapalı','noSubtitles'=>'Bu kaynak için altyazı yok.','loadingEpisodes'=>'Bölümler yükleniyor…','noEpisodes'=>'Bu sezon için bölüm yok.','sourceLoading'=>'Kaynak açılıyor…','sourceLoaded'=>'Kaynak sayfası açıldı. Oynatmayı oradan başlatın.','sourceTimeout'=>'Kaynak oynatmayı doğrulamadı. Başka bir kaynak deneyin.','sourceFailed'=>'Kaynak açılamadı. Başka bir kaynak deneyin.','noSources'=>'Şu anda oynatılabilir kaynak yok.','unplayable'=>'Bu kaynak doğrudan oynatma bağlantısı sunmuyor.','streamError'=>'Oynatma başarısız. Başka bir kaynak deneyin.','availableQuality'=>'Otomatik','liveSource'=>'Yedek akış'],
];
$copy = $playerCopy[$playerLang];

if ($isVOD) {
    $tmdbId = (int)($_GET['id'] ?? 0);
    $season = max(1, (int)($_GET['season'] ?? 1));
    $episode = max(1, (int)($_GET['episode'] ?? 1));
    if (!$tmdbId) { http_response_code(404); die('Invalid VOD request'); }
    
    if ($mediaType === 'movie') {
        $vodItem = tmdb_get_movie_details($tmdbId, $playerLang);
        if (!$vodItem) $vodItem = tmdb_get_movie_details($tmdbId, 'en');
        $title = $vodItem['title'] ?? $copy['movie'];
        $subTitle = $vodItem['year'] ?? '';
        $imdbId = $vodItem['imdb_id'] ?? '';
        $poster = $vodItem['poster'] ?? '';
        $backdrop = $vodItem['backdrop'] ?? '';
        $totalSeasons = 0;
    } else {
        $vodItem = tmdb_get_series_details($tmdbId, $playerLang);
        if (!$vodItem) $vodItem = tmdb_get_series_details($tmdbId, 'en');
        $title = $vodItem['title'] ?? $copy['series'];
        $subTitle = sprintf($copy['seasonEpisode'], $season, $episode);
        $imdbId = $vodItem['imdb_id'] ?? '';
        $poster = $vodItem['poster'] ?? '';
        $backdrop = $vodItem['backdrop'] ?? '';
        $totalSeasons = $vodItem['number_of_seasons'] ?? 1;
    }
    $isFav = isLoggedIn() ? isWatchlisted(getUserId(), $mediaType, $tmdbId) : false;
    $savedProgress = isLoggedIn() ? getMediaWatchProgress(getUserId(), $mediaType, $tmdbId, $season, $episode) : null;
    $savedCurrentTime = $savedProgress ? (float)$savedProgress['current_time'] : 0;
} else {
    // Live TV Channel
    $token = $_GET['token'] ?? '';
    if (empty($token)) { http_response_code(403); die('Access denied'); }
    $result = validateToken($token);
    if (!$result) { http_response_code(403); die('Invalid token'); }
    $channel = getChannelById($result['id']);
    if (!$channel) { http_response_code(404); die('Not found'); }
    $streamIdx = $result['stream'];
    $streamCount = getStreamCount($channel);
    for ($i = 0; $i < $streamCount; $i++) {
        $upstreamUrl = getStreamUrl($channel, $i);
        $liveStreams[] = [
            'server_name' => $copy['liveSource'] . ' ' . ($i + 1),
            'name' => $copy['liveSource'] . ' ' . ($i + 1),
            'type' => preg_match('/\.m3u8(?:$|[?#])/i', $upstreamUrl) ? 'hls' : 'direct',
            'url' => 'proxy.php?token=' . rawurlencode(generateToken($channel['id'], $i)),
        ];
    }
    $isFav = isLoggedIn() ? isFavorited(getUserId(), $channel['id']) : false;
    $title = $channel['name'];
    $subTitle = $copy['live'];
    $poster = $channel['cover_image'] ?? '';
    $backdrop = '';
    
    if (isLoggedIn()) {
        addWatchHistory(getUserId(), $channel['id']);
    }
}
?>
<!DOCTYPE html>
<html lang="<?= htmlspecialchars($playerLang, ENT_QUOTES, 'UTF-8') ?>" dir="<?= $playerLang === 'ar' ? 'rtl' : 'ltr' ?>">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no, viewport-fit=cover">
    <title><?= htmlspecialchars($title) ?> - بت Live</title>
    <link rel="icon" type="image/png" href="assets/images/logo.png">
    
    <!-- Fonts & FontAwesome -->
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@400;600;700;800;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    
    <style>
    :root {
        --accent: #00d2ff;
        --accent-glow: rgba(0, 210, 255, 0.4);
        --bg-glass: rgba(12, 14, 22, 0.88);
        --border-glass: rgba(255, 255, 255, 0.14);
        --ease-spring: cubic-bezier(0.2, 0.9, 0.2, 1);
        --safe-top: env(safe-area-inset-top, 0px);
        --safe-bottom: env(safe-area-inset-bottom, 0px);
    }
    * { margin:0; padding:0; box-sizing:border-box; -webkit-tap-highlight-color:transparent; }
    html, body {
        width:100%; height:100%; overflow:hidden; background:#000;
        font-family:'Cairo', -apple-system, sans-serif; user-select:none; -webkit-user-select:none;
        color:#fff;
    }
    .player-wrap {
        width:100%; height:100%; display:flex; flex-direction:column; position:relative; background:#000;
    }
    #videoViewport {
        flex:1; display:flex; align-items:center; justify-content:center; position:relative; overflow:hidden; background:#000;
    }
    #htmlVideo {
        width:100%; height:100%; object-fit:contain; outline:none; display:block;
    }
    #embedFrame {
        width:100%; height:100%; border:none; outline:none; display:none; background:#000; position:absolute; inset:0; z-index:10;
    }

    /* Ambient glow */
    .player-backdrop-blur {
        position:absolute; inset:0; background-size:cover; background-position:center;
        filter:blur(50px) brightness(0.25); transform:scale(1.15); opacity:0.5; pointer-events:none; z-index:1;
    }

    /* Loading Spinner */
    .loading-screen {
        position:absolute; inset:0; display:flex; flex-direction:column; align-items:center; justify-content:center;
        background:rgba(4, 5, 8, 0.92); z-index:25; backdrop-filter:blur(12px);
        transition:opacity 0.3s ease;
    }
    .loading-spinner {
        width:50px; height:50px; border:3px solid rgba(0, 210, 255, 0.15); border-top-color:var(--accent);
        border-radius:50%; animation:spin 0.75s linear infinite; box-shadow:0 0 20px var(--accent-glow);
    }
    .loading-screen p {
        color:#94a3b8; margin-top:16px; font-size:0.9rem; font-weight:700;
    }
    @keyframes spin { to { transform:rotate(360deg); } }

    /* Top Navigation Bar */
    .top-bar {
        position:absolute; top:0; left:0; right:0; z-index:40;
        display:flex; align-items:center; justify-content:space-between;
        padding:calc(12px + var(--safe-top)) 16px 12px 16px;
        background:linear-gradient(180deg, rgba(5, 6, 10, 0.92) 0%, rgba(5, 6, 10, 0) 100%);
        opacity:1; transition:opacity 0.3s var(--ease-spring), transform 0.3s var(--ease-spring);
    }
    .player-wrap.idle .top-bar {
        opacity:0; transform:translateY(-15px); pointer-events:none;
    }
    .glass-round-btn {
        color:#fff; text-decoration:none; width:40px; height:40px;
        display:flex; align-items:center; justify-content:center; border-radius:50%;
        background:rgba(255,255,255,0.08); border:1px solid var(--border-glass);
        backdrop-filter:blur(16px); -webkit-backdrop-filter:blur(16px);
        transition:all 0.2s var(--ease-spring); font-size:0.95rem; cursor:pointer;
    }
    .glass-round-btn:hover { background:rgba(255,255,255,0.18); transform:scale(1.06); }
    .glass-round-btn:active { transform:scale(0.92); }
    .top-meta-box {
        text-align:center; flex:1; margin:0 14px; overflow:hidden;
    }
    .top-actions {
        display:flex; align-items:center; justify-content:flex-end; gap:8px; flex-shrink:0;
    }
    .player-wrap.embed-mode .bottom-bar { display:none !important; }
    .player-wrap.embed-mode #embedFrame { z-index:10; }
    .top-title {
        font-size:1.05rem; font-weight:800; white-space:nowrap; overflow:hidden; text-overflow:ellipsis;
    }
    .top-subtitle {
        font-size:0.75rem; color:#94a3b8; font-weight:600;
    }

    /* Bottom Controls Toolbar */
    .bottom-bar {
        position:absolute; bottom:0; left:0; right:0; z-index:40;
        padding:35px 16px calc(14px + var(--safe-bottom)) 16px;
        background:linear-gradient(0deg, rgba(5, 6, 10, 0.96) 0%, rgba(5, 6, 10, 0) 100%);
        opacity:1; transition:opacity 0.3s var(--ease-spring), transform 0.3s var(--ease-spring);
        display:flex; flex-direction:column; gap:10px;
    }
    .player-wrap.idle .bottom-bar {
        opacity:0; transform:translateY(15px); pointer-events:none;
    }

    /* Controls Row */
    .controls-row {
        display:flex; align-items:center; justify-content:space-between; gap:8px; flex-wrap:wrap;
    }
    .ctrl-left, .ctrl-right {
        display:flex; align-items:center; gap:8px; flex-wrap:wrap;
    }
    .ctrl-btn {
        background:rgba(255, 255, 255, 0.08); border:1px solid var(--border-glass);
        color:rgba(255, 255, 255, 0.9); width:38px; height:38px; border-radius:12px;
        display:flex; align-items:center; justify-content:center; cursor:pointer; font-size:0.92rem;
        transition:all 0.2s var(--ease-spring); backdrop-filter:blur(16px);
    }
    .ctrl-btn:hover { background:rgba(255, 255, 255, 0.18); color:#fff; transform:scale(1.05); }
    .ctrl-btn:active { transform:scale(0.92); }

    /* Custom Pill Selector Buttons (Server & Quality) */
    .ctrl-pill-btn {
        background:rgba(18, 22, 34, 0.85); border:1px solid var(--border-glass);
        color:var(--accent); text-decoration:none; padding:8px 14px; border-radius:30px;
        display:flex; align-items:center; gap:8px; cursor:pointer; font-size:0.82rem; font-weight:800;
        transition:all 0.2s var(--ease-spring); backdrop-filter:blur(20px); -webkit-backdrop-filter:blur(20px);
        box-shadow:0 4px 14px rgba(0, 0, 0, 0.5);
    }
    .ctrl-pill-btn:hover {
        background:rgba(28, 34, 52, 0.95); border-color:rgba(0, 210, 255, 0.4); transform:translateY(-1px);
    }
    .ctrl-pill-btn:active { transform:scale(0.94); }

    /* Progress Bar */
    .progress-bar-wrap {
        width:100%; height:7px; background:rgba(255, 255, 255, 0.15); border-radius:6px;
        cursor:pointer; position:relative; transition:height 0.2s;
    }
    .progress-bar-wrap:hover { height:10px; }
    .progress-current {
        position:absolute; top:0; left:0; height:100%; background:var(--accent); border-radius:6px; width:0;
    }
    .time-display {
        font-size:0.78rem; font-weight:700; color:#cbd5e1; direction:ltr; margin:0 4px;
    }

    /* =============================================================
       DARK GLASS POPUP MODAL SHEETS (Server & Resolution Modals)
       ============================================================= */
    .glass-picker-overlay {
        position:fixed; inset:0; z-index:120; background:rgba(0, 0, 0, 0.7);
        backdrop-filter:blur(16px); -webkit-backdrop-filter:blur(16px);
        display:none; align-items:flex-end; justify-content:center;
        opacity:0; transition:opacity 0.25s var(--ease-spring);
    }
    @media (min-width: 600px) {
        .glass-picker-overlay { align-items:center; padding:20px; }
    }
    .glass-picker-overlay.active { display:flex; opacity:1; }

    .glass-picker-sheet {
        width:100%; max-width:500px; max-height:82vh; border-radius:28px 28px 0 0;
        background:rgba(12, 15, 24, 0.94); border:1px solid var(--border-glass);
        box-shadow:0 -20px 40px rgba(0, 0, 0, 0.85); backdrop-filter:blur(30px);
        display:flex; flex-direction:column; overflow:hidden;
        transform:translateY(100%); transition:transform 0.32s var(--ease-spring);
    }
    @media (min-width: 600px) {
        .glass-picker-sheet {
            border-radius:26px; transform:scale(0.95) translateY(20px);
            box-shadow:0 25px 50px rgba(0, 0, 0, 0.9), inset 0 1px 1px rgba(255, 255, 255, 0.15);
        }
    }
    .glass-picker-overlay.active .glass-picker-sheet {
        transform:translateY(0) scale(1);
    }

    .glass-picker-header {
        padding:18px 22px; display:flex; align-items:center; justify-content:space-between;
        border-bottom:1px solid rgba(255, 255, 255, 0.08);
    }
    .glass-picker-title {
        font-size:1.05rem; font-weight:800; display:flex; align-items:center; gap:10px;
    }
    .glass-picker-body {
        padding:16px 20px; overflow-y:auto; display:flex; flex-direction:column; gap:10px;
    }
    .picker-card-row {
        display:flex; align-items:center; justify-content:space-between;
        padding:14px 16px; border-radius:16px;
        background:rgba(255, 255, 255, 0.04); border:1px solid rgba(255, 255, 255, 0.06);
        cursor:pointer; transition:all 0.2s var(--ease-spring);
    }
    .picker-card-row:hover {
        background:rgba(255, 255, 255, 0.1); transform:translateX(-3px);
    }
    .picker-card-row:active { transform:scale(0.96); }
    .picker-card-row.active {
        background:rgba(0, 210, 255, 0.14); border-color:rgba(0, 210, 255, 0.4);
    }
    .picker-info-box h4 {
        font-size:0.92rem; font-weight:800; margin-bottom:3px;
    }
    .picker-info-box p {
        font-size:0.75rem; color:#94a3b8;
    }
    .picker-badge-pill {
        padding:4px 10px; border-radius:30px; font-size:0.72rem; font-weight:700;
        background:rgba(0, 210, 255, 0.15); color:var(--accent);
    }

    /* Episodes Sheet */
    .episode-card-row {
        display:flex; align-items:center; gap:12px; padding:10px 14px; border-radius:14px;
        background:rgba(255, 255, 255, 0.04); border:1px solid rgba(255, 255, 255, 0.06);
        cursor:pointer; transition:all 0.2s var(--ease-spring); text-decoration:none; color:inherit;
    }
    .episode-card-row:hover { background:rgba(255, 255, 255, 0.1); }
    .episode-card-row.current { border-color:var(--accent); background:rgba(0, 210, 255, 0.12); }
    .ep-still-img {
        width:86px; aspect-ratio:16/9; border-radius:8px; object-fit:cover; background:#111; flex-shrink:0;
    }

    /* Player Toast */
    .player-toast {
        position:absolute; top:70px; left:50%; transform:translateX(-50%); z-index:60;
        padding:8px 18px; border-radius:30px; background:rgba(18, 20, 28, 0.92);
        border:1px solid var(--border-glass); backdrop-filter:blur(20px);
        font-size:0.82rem; font-weight:700; color:#fff; opacity:0; pointer-events:none;
        transition:all 0.3s;
    }
    .player-toast.show { opacity:1; transform:translateX(-50%) translateY(5px); }
    @media (max-width: 520px) {
        .top-bar { padding-inline:8px; }
        .top-meta-box { margin-inline:6px; }
        .top-actions { gap:4px; }
        .top-actions .ctrl-pill-btn { width:34px; height:34px; padding:0; justify-content:center; }
        .top-actions .ctrl-pill-btn span { display:none; }
        .top-actions .glass-round-btn { width:34px; height:34px; }
    }
    </style>
</head>
<body>

<div class="player-wrap" id="playerWrap">
    
    <!-- Ambient Backdrop Glow -->
    <?php if ($backdrop): ?>
        <div class="player-backdrop-blur" style="background-image: url('<?= htmlspecialchars($backdrop) ?>');"></div>
    <?php endif; ?>

    <!-- Top Bar -->
    <div class="top-bar" id="topBar">
        <a href="javascript:history.back()" class="glass-round-btn" title="<?= htmlspecialchars($copy['back'], ENT_QUOTES, 'UTF-8') ?>">
            <i class="fas fa-arrow-right"></i>
        </a>
        <div class="top-meta-box">
            <h1 class="top-title"><?= htmlspecialchars($title) ?></h1>
            <span class="top-subtitle"><?= htmlspecialchars($subTitle) ?></span>
        </div>
        <div class="top-actions">
            <a class="ctrl-pill-btn" id="openExternalSourceBtn" href="#" data-source-url="" target="_blank" rel="noopener noreferrer" title="<?= htmlspecialchars($copy['openExternal'], ENT_QUOTES, 'UTF-8') ?>" style="display:none;">
                <i class="fas fa-arrow-up-right-from-square"></i><span><?= htmlspecialchars($copy['openExternal'], ENT_QUOTES, 'UTF-8') ?></span>
            </a>
            <?php if ($isVOD || $streamCount > 1): ?>
                <button class="ctrl-pill-btn" id="openServerModalBtn" title="<?= htmlspecialchars($copy['servers'], ENT_QUOTES, 'UTF-8') ?>">
                    <i class="fas fa-server"></i>
                    <span id="currentServerLabel"><?= htmlspecialchars($copy['servers'], ENT_QUOTES, 'UTF-8') ?></span>
                </button>
            <?php endif; ?>
            <button class="ctrl-pill-btn" id="openQualityModalBtn" title="<?= htmlspecialchars($copy['quality'], ENT_QUOTES, 'UTF-8') ?>" style="display:none;">
                <i class="fas fa-sliders"></i><span id="currentQualityLabel"><?= htmlspecialchars($copy['availableQuality'], ENT_QUOTES, 'UTF-8') ?></span>
            </button>
            <button class="ctrl-pill-btn" id="openSubtitleModalBtn" title="<?= htmlspecialchars($copy['subtitles'], ENT_QUOTES, 'UTF-8') ?>" style="display:none;">
                <i class="fas fa-closed-captioning"></i><span><?= htmlspecialchars($copy['subtitles'], ENT_QUOTES, 'UTF-8') ?></span>
            </button>
            <?php if ($mediaType === 'series'): ?>
                <button class="glass-round-btn" id="nextEpBtn" title="<?= htmlspecialchars($copy['nextEpisode'], ENT_QUOTES, 'UTF-8') ?>"><i class="fas fa-step-forward"></i></button>
                <button class="glass-round-btn" id="openEpisodesBtn" title="<?= htmlspecialchars($copy['episodes'], ENT_QUOTES, 'UTF-8') ?>"><i class="fas fa-list-ul"></i></button>
            <?php endif; ?>
            <button class="glass-round-btn" id="fullscreenBtn" title="<?= htmlspecialchars($copy['fullscreen'], ENT_QUOTES, 'UTF-8') ?>"><i class="fas fa-expand"></i></button>
            <button class="glass-round-btn <?= $isFav ? 'active' : '' ?>" id="vodFavBtn" title="<?= htmlspecialchars($copy['favorite'], ENT_QUOTES, 'UTF-8') ?>">
                <i class="fas fa-heart" style="<?= $isFav ? 'color:#ef4444;' : '' ?>"></i>
            </button>
        </div>
    </div>

    <!-- Video Viewport -->
    <div id="videoViewport">
        
        <!-- Loading Screen -->
        <div class="loading-screen" id="loadingScreen">
            <div class="loading-spinner"></div>
            <p id="loadingStatus"><?= htmlspecialchars($copy['loading'], ENT_QUOTES, 'UTF-8') ?></p>
        </div>

        <!-- Video Element (For HLS & Direct MP4) -->
        <video id="htmlVideo" playsinline preload="auto" style="display:none;"></video>

        <!-- External sources keep their own playback controls; app controls are hidden in embed mode. -->
        <iframe id="embedFrame" allowfullscreen="true" webkitallowfullscreen="true" mozallowfullscreen="true" allow="autoplay; clipboard-write; encrypted-media; picture-in-picture; fullscreen" referrerpolicy="strict-origin-when-cross-origin" style="display:none;"></iframe>

    </div>

    <!-- Quality Options Modal (Dynamic based on stream) -->
    <div class="glass-picker-overlay" id="qualityPickerModal">
        <div class="glass-picker-sheet">
            <div class="glass-picker-header">
                <div class="glass-picker-title">
                    <i class="fas fa-sliders" style="color:var(--accent);"></i>
                    <span><?= htmlspecialchars($copy['chooseQuality'], ENT_QUOTES, 'UTF-8') ?></span>
                </div>
                <button class="glass-round-btn" id="closeQualityModal" style="width:34px; height:34px;"><i class="fas fa-times"></i></button>
            </div>
            <div class="glass-picker-body" id="qualityListBody"></div>
        </div>
    </div>

    <div class="glass-picker-overlay" id="subtitlePickerModal">
        <div class="glass-picker-sheet">
            <div class="glass-picker-header">
                <div class="glass-picker-title"><i class="fas fa-closed-captioning" style="color:var(--accent);"></i><span><?= htmlspecialchars($copy['chooseSubtitle'], ENT_QUOTES, 'UTF-8') ?></span></div>
                <button class="glass-round-btn" id="closeSubtitleModal" style="width:34px; height:34px;"><i class="fas fa-times"></i></button>
            </div>
            <div class="glass-picker-body" id="subtitleListBody"></div>
        </div>
    </div>

    <!-- Bottom Bar Controls -->
    <div class="bottom-bar" id="bottomBar">
        
        <!-- Progress Bar (for VOD direct video) -->
        <div class="progress-bar-wrap" id="progressBarWrap" style="display:none;">
            <div class="progress-current" id="progressCurrent"></div>
        </div>

        <div class="controls-row">
            
            <!-- Native playback controls are only shown for a direct media source. -->
            <div class="ctrl-left">
                <button class="ctrl-btn" id="playPauseBtn" title="<?= htmlspecialchars($copy['play'], ENT_QUOTES, 'UTF-8') ?>"><i class="fas fa-play"></i></button>
                <span class="time-display" id="timeDisplay"><?= $isVOD ? 'VOD Stream' : '● LIVE' ?></span>
            </div>

        </div>
    </div>

</div>

<!-- =============================================================
     1. SERVER SELECTION MODAL SHEET (نافذة اختيار السيرفر المنبثقة)
     ============================================================= -->
<div class="glass-picker-overlay" id="serverPickerModal">
    <div class="glass-picker-sheet">
        <div class="glass-picker-header">
            <div class="glass-picker-title">
                <i class="fas fa-server" style="color:var(--accent);"></i>
                <span><?= htmlspecialchars($copy['chooseServer'], ENT_QUOTES, 'UTF-8') ?></span>
            </div>
            <button class="glass-round-btn" id="closeServerModal" style="width:34px; height:34px;"><i class="fas fa-times"></i></button>
        </div>
        <div class="glass-picker-body" id="serverListBody"></div>
    </div>
</div>

<!-- =============================================================
     3. EPISODES SELECTION SHEET (درج الحلقات)
     ============================================================= -->
<?php if ($mediaType === 'series'): ?>
<div class="glass-picker-overlay" id="episodesSheet">
    <div class="glass-picker-sheet">
        <div class="glass-picker-header">
            <div class="glass-picker-title">
                <i class="fas fa-film" style="color:var(--accent);"></i>
                <span><?= htmlspecialchars($copy['episodes'], ENT_QUOTES, 'UTF-8') ?> • <?= htmlspecialchars(sprintf($playerLang === 'ar' ? 'الموسم %d' : ($playerLang === 'fr' ? 'Saison %d' : ($playerLang === 'es' ? 'Temporada %d' : ($playerLang === 'de' ? 'Staffel %d' : ($playerLang === 'tr' ? 'Sezon %d' : 'Season %d')))), $season), ENT_QUOTES, 'UTF-8') ?></span>
            </div>
            <button class="glass-round-btn" id="closeEpisodesSheet" style="width:34px; height:34px;"><i class="fas fa-times"></i></button>
        </div>
        <div class="glass-picker-body" id="episodesListBody">
            <div style="text-align:center; padding:25px; color:#94a3b8;"><i class="fas fa-spinner fa-spin"></i> <?= htmlspecialchars($copy['loadingEpisodes'], ENT_QUOTES, 'UTF-8') ?></div>
        </div>
    </div>
</div>
<?php endif; ?>

<!-- =============================================================
     4. TORRENT SOURCE GLASS MODAL SHEET
     ============================================================= -->
<div class="glass-picker-overlay" id="torrentNoticeModal">
    <div class="glass-picker-sheet" style="max-width:480px; text-align:center;">
        <div class="glass-picker-header" style="justify-content:center; position:relative;">
            <div class="glass-picker-title" style="gap:10px;">
                <i class="fas fa-magnet" style="color:var(--accent); font-size:1.3rem;"></i>
                <span>مصدر تورنت خارجي</span>
            </div>
            <button class="glass-round-btn" id="closeTorrentModal" style="position:absolute; left:16px; top:16px; width:34px; height:34px;"><i class="fas fa-times"></i></button>
        </div>
        <div class="glass-picker-body" style="padding:22px 18px; display:flex; flex-direction:column; align-items:center;">
            <p style="font-size:0.88rem; color:#cbd5e1; line-height:1.7; margin-bottom:18px;">
                هذا المصدر عبارة عن ملف تورنت يحتاج تطبيقاً خارجياً (أو قم بربط Real-Debrid في حسابك لتحويله لسيرفر فائق السرعة يعمل مباشرة داخل المتصفح).
            </p>
            <div style="display:flex; flex-direction:column; gap:10px; width:100%;">
                <button type="button" id="torrentSwitchToDirectBtn" class="glass-picker-item active" style="justify-content:center; gap:8px; font-weight:800; background:linear-gradient(180deg,rgba(255,255,255,.35),transparent 55%),var(--accent); color:#040d1a;">
                    <i class="fas fa-bolt"></i> تشغيل سيرفر مباشر سحابي
                </button>
                <a id="torrentExternalLink" href="#" class="glass-picker-item" style="justify-content:center; gap:8px; text-decoration:none;">
                    <i class="fas fa-external-link-alt"></i> فتح المغناطيس في تطبيق خارجي
                </a>
            </div>
        </div>
    </div>
</div>

<!-- =============================================================
     5. NO SOURCE GLASS MODAL SHEET
     ============================================================= -->
<div class="glass-picker-overlay" id="noSourceModal">
    <div class="glass-picker-sheet" style="max-width:500px; text-align:center;">
        <div class="glass-picker-header" style="justify-content:center; position:relative;">
            <div class="glass-picker-title" style="gap:10px;">
                <i class="fas fa-satellite-dish" style="color:var(--accent); font-size:1.3rem;"></i>
                <span>مصادر التشغيل</span>
            </div>
            <button class="glass-round-btn" id="closeNoSourceModal" style="position:absolute; left:16px; top:16px; width:34px; height:34px;"><i class="fas fa-times"></i></button>
        </div>
        <div class="glass-picker-body" style="padding:22px 18px; display:flex; flex-direction:column; align-items:center;">
            <p id="noSourceMessageText" style="font-size:0.88rem; color:#cbd5e1; line-height:1.7; margin-bottom:18px;">
                لم يتم العثور على مصادر تشغيل لهذا المحتوى. يمكنك ربط إضافة Stremio أو تفعيل Real-Debrid بحسابك.
            </p>
            <div style="display:flex; gap:10px; justify-content:center; width:100%; flex-wrap:wrap;">
                <a href="dashboard.php?tab=stream-source" class="glass-picker-item active" style="flex:1; justify-content:center; gap:8px; text-decoration:none; background:var(--accent); color:#040d1a; font-weight:800;">
                    <i class="fas fa-gear"></i> إدارة المصادر في حسابي
                </a>
                <a href="index.php" class="glass-picker-item" style="flex:1; justify-content:center; gap:8px; text-decoration:none;">
                    <i class="fas fa-home"></i> الرئيسية
                </a>
            </div>
        </div>
    </div>
</div>

<!-- Toast in Player -->
<div class="player-toast" id="playerToast"></div>

<script src="https://cdn.jsdelivr.net/npm/hls.js@1.7.3"></script>

<script>
(function () {
    'use strict';

    var IS_VOD = <?= $isVOD ? 'true' : 'false' ?>;
    var MEDIA_TYPE = <?= json_encode($mediaType, JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var TMDB_ID = <?= $isVOD ? (int)$tmdbId : 0 ?>;
    var IMDB_ID = <?= json_encode($isVOD ? $imdbId : '', JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var CURRENT_SEASON = <?= $isVOD ? (int)$season : 1 ?>;
    var CURRENT_EPISODE = <?= $isVOD ? (int)$episode : 1 ?>;
    var CHANNEL_ID = <?= $isVOD ? 0 : (int)$channel['id'] ?>;
    var INITIAL_STREAM_INDEX = <?= $isVOD ? 0 : (int)$streamIdx ?>;
    var SAVED_PROGRESS_TIME = <?= $isVOD ? (float)$savedCurrentTime : 0 ?>;
    var TITLE = <?= json_encode($title, JSON_UNESCAPED_UNICODE | JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var POSTER = <?= json_encode($poster, JSON_UNESCAPED_UNICODE | JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var PLAYER_LANG = <?= json_encode($playerLang) ?>;
    var COPY = <?= json_encode($copy, JSON_UNESCAPED_UNICODE | JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var APP_LOGGED_IN = <?= isLoggedIn() ? 'true' : 'false' ?>;
    var IS_FAVORITED = <?= $isFav ? 'true' : 'false' ?>;
    var activeStreams = IS_VOD ? [] : <?= json_encode($liveStreams, JSON_UNESCAPED_UNICODE | JSON_HEX_TAG | JSON_HEX_APOS | JSON_HEX_QUOT | JSON_HEX_AMP) ?>;
    var currentStreamIndex = -1;
    var attemptedStreams = {};
    var hls = null;
    var sourceTimer = null;
    var nativeLoadHandler = null;
    var mediaAttemptId = 0;
    var saveTimer = null;
    var isSeeking = false;

    var wrap = document.getElementById('playerWrap');
    var video = document.getElementById('htmlVideo');
    var iframe = document.getElementById('embedFrame');
    var loadingScreen = document.getElementById('loadingScreen');
    var loadingStatus = document.getElementById('loadingStatus');
    var playPauseBtn = document.getElementById('playPauseBtn');
    var fullscreenBtn = document.getElementById('fullscreenBtn');
    var playerToast = document.getElementById('playerToast');
    var openServerModalBtn = document.getElementById('openServerModalBtn');
    var openExternalSourceBtn = document.getElementById('openExternalSourceBtn');
    var serverPickerModal = document.getElementById('serverPickerModal');
    var closeServerModal = document.getElementById('closeServerModal');
    var serverListBody = document.getElementById('serverListBody');
    var currentServerLabel = document.getElementById('currentServerLabel');
    var openQualityModalBtn = document.getElementById('openQualityModalBtn');
    var qualityPickerModal = document.getElementById('qualityPickerModal');
    var closeQualityModal = document.getElementById('closeQualityModal');
    var qualityListBody = document.getElementById('qualityListBody');
    var currentQualityLabel = document.getElementById('currentQualityLabel');
    var openSubtitleModalBtn = document.getElementById('openSubtitleModalBtn');
    var subtitlePickerModal = document.getElementById('subtitlePickerModal');
    var closeSubtitleModal = document.getElementById('closeSubtitleModal');
    var subtitleListBody = document.getElementById('subtitleListBody');
    var progressBar = document.getElementById('progressBarWrap');
    var progressCurrent = document.getElementById('progressCurrent');
    var timeDisplay = document.getElementById('timeDisplay');
    var vodFavBtn = document.getElementById('vodFavBtn');
    var openEpisodesBtn = document.getElementById('openEpisodesBtn');
    var episodesSheet = document.getElementById('episodesSheet');
    var closeEpisodesSheet = document.getElementById('closeEpisodesSheet');
    var episodesListBody = document.getElementById('episodesListBody');
    var nextEpBtn = document.getElementById('nextEpBtn');

    function showToast(message) {
        if (!playerToast) return;
        playerToast.textContent = message;
        playerToast.classList.add('show');
        clearTimeout(playerToast._timer);
        playerToast._timer = setTimeout(function () { playerToast.classList.remove('show'); }, 2800);
    }

    function showLoading(message) {
        if (!loadingScreen) return;
        var spinner = loadingScreen.querySelector('.loading-spinner');
        if (spinner) spinner.style.display = 'block';
        if (loadingStatus) loadingStatus.textContent = message || COPY.loading;
        loadingScreen.style.display = 'flex';
    }

    function hideLoading() {
        if (loadingScreen) loadingScreen.style.display = 'none';
    }

    function showPlaybackError(message) {
        if (!loadingScreen) return;
        var spinner = loadingScreen.querySelector('.loading-spinner');
        if (spinner) spinner.style.display = 'none';
        if (loadingStatus) loadingStatus.textContent = message || COPY.streamError;
        loadingScreen.style.display = 'flex';
    }

    function showNoSourceModal(message) {
        if (!loadingScreen) return;
        loadingScreen.innerHTML = 
            '<div style="max-width:440px; padding:28px 22px; background:rgba(14,18,28,0.95); border:1px solid rgba(0,210,255,0.35); border-radius:22px; text-align:center; box-shadow:0 12px 40px rgba(0,0,0,0.85); backdrop-filter:blur(22px);">' +
                '<div style="width:58px; height:58px; border-radius:50%; background:rgba(0,210,255,0.15); color:var(--accent); display:flex; align-items:center; justify-content:center; margin:0 auto 16px auto; font-size:1.6rem;"><i class="fas fa-plug-circle-exclamation"></i></div>' +
                '<h3 style="font-size:1.2rem; font-weight:800; color:#fff; margin-bottom:10px;">إعداد مصدر البث مطلوب</h3>' +
                '<p style="font-size:0.86rem; color:#94a3b8; line-height:1.6; margin-bottom:16px;">' + (message || 'لم تقم بضبط مصدر الأفلام والمسلسلات الخاص بك بعد (Torrentio أو أي Stremio Addon). يمكنك ربطه بحسابك بسهولة في ثوانٍ.') + '</p>' +
                '<div style="text-align:right; background:rgba(255,255,255,0.04); border-radius:12px; padding:12px; margin-bottom:18px; font-size:0.78rem; color:#cbd5e1; line-height:1.6;">' +
                    '<div><strong>1.</strong> ادخل: <a href="https://stremio-addons.net/addons/torrentio" target="_blank" style="color:var(--accent); text-decoration:underline;">stremio-addons.net/addons/torrentio</a></div>' +
                    '<div><strong>2.</strong> اضغط السهم بجانب <strong>INSTALL</strong> ثم <strong>Copy manifest URL</strong>.</div>' +
                    '<div><strong>3.</strong> الصق الرابط في إعدادات حسابك.</div>' +
                '</div>' +
                '<div style="display:flex; gap:10px; justify-content:center;">' +
                    '<a href="dashboard.php?tab=stream-source" style="display:inline-flex; align-items:center; gap:6px; background:var(--accent); color:#040d1a; padding:10px 18px; border-radius:10px; font-weight:800; text-decoration:none; font-size:0.88rem;"><i class="fas fa-gear"></i> إعداد المصدر في حسابي</a>' +
                    '<a href="index.php" style="display:inline-flex; align-items:center; gap:6px; background:rgba(255,255,255,0.1); color:#fff; padding:10px 14px; border-radius:10px; font-weight:700; text-decoration:none; font-size:0.88rem;">الرئيسية</a>' +
                '</div>' +
            '</div>';
        loadingScreen.style.display = 'flex';
    }

    var hasResumed = false;
    function attemptResumePlayback() {
        if (hasResumed || !IS_VOD) return;
        var targetTime = 0;
        if (typeof SAVED_PROGRESS_TIME !== 'undefined' && SAVED_PROGRESS_TIME > 10) {
            targetTime = SAVED_PROGRESS_TIME;
        } else {
            try {
                var prog = JSON.parse(localStorage.getItem('bitlive_progress') || '{}');
                var key = MEDIA_TYPE + '_' + TMDB_ID + '_' + CURRENT_SEASON + '_' + CURRENT_EPISODE;
                if (prog[key] && prog[key].current_time > 10) {
                    targetTime = prog[key].current_time;
                }
            } catch (e) {}
        }
        if (targetTime > 10) {
            hasResumed = true;
            setTimeout(function () {
                try {
                    if (video && (!video.duration || targetTime < video.duration - 15)) {
                        video.currentTime = targetTime;
                        showToast('تم استئناف المشاهدة من ' + formatTime(targetTime));
                    }
                } catch (e) {}
            }, 400);
        }
    }

    function safeSourceUrl(rawUrl) {
        if (!rawUrl || typeof rawUrl !== 'string') return null;
        if (rawUrl.indexOf('magnet:') === 0) return rawUrl;
        try {
            var parsed = new URL(rawUrl, window.location.href);
            if (parsed.protocol !== 'https:' && parsed.protocol !== 'http:' && parsed.origin !== window.location.origin) return null;
            if (parsed.username || parsed.password) return null;
            return parsed.href;
        } catch (e) {
            return null;
        }
    }

    function isHlsUrl(url) {
        try { return /\.m3u8$/i.test(new URL(url, window.location.href).pathname); }
        catch (e) { return false; }
    }

    function stopCurrentMedia() {
        mediaAttemptId++;
        clearTimeout(sourceTimer);
        iframe.onload = null;
        iframe.onerror = null;
        if (hls) {
            hls.destroy();
            hls = null;
        }
        if (nativeLoadHandler) {
            video.removeEventListener('loadedmetadata', nativeLoadHandler);
            nativeLoadHandler = null;
        }
        video.onerror = null;
        video.pause();
        video.removeAttribute('src');
        video.querySelectorAll('track[data-player-track="1"]').forEach(function (track) { track.remove(); });
        video.load();
        iframe.removeAttribute('src');
    }

    function setPlaybackMode(mode) {
        var embedMode = mode === 'embed';
        wrap.classList.toggle('embed-mode', embedMode);
        video.style.display = embedMode ? 'none' : (mode === 'video' ? 'block' : 'none');
        iframe.style.display = embedMode ? 'block' : 'none';
        if (playPauseBtn) playPauseBtn.style.display = mode === 'video' ? 'flex' : 'none';
        if (openQualityModalBtn) openQualityModalBtn.style.display = 'none';
        if (openSubtitleModalBtn) openSubtitleModalBtn.style.display = mode === 'video' ? 'flex' : 'none';
        if (openExternalSourceBtn) openExternalSourceBtn.style.display = embedMode && openExternalSourceBtn.dataset.sourceUrl ? 'flex' : 'none';
        if (progressBar) progressBar.style.display = 'none';
        if (timeDisplay) timeDisplay.textContent = IS_VOD ? 'VOD' : '● LIVE';
    }

    function resetIdle() {
        if (wrap.classList.contains('embed-mode')) {
            wrap.classList.remove('idle');
            return;
        }
        wrap.classList.remove('idle');
        clearTimeout(wrap._idleTimer);
        wrap._idleTimer = setTimeout(function () { wrap.classList.add('idle'); }, 3800);
    }
    wrap.addEventListener('mousemove', resetIdle);
    wrap.addEventListener('touchstart', resetIdle);
    wrap.addEventListener('click', resetIdle);

    function updatePlayButton() {
        if (!playPauseBtn) return;
        playPauseBtn.innerHTML = video.paused ? '<i class="fas fa-play"></i>' : '<i class="fas fa-pause"></i>';
        playPauseBtn.title = video.paused ? COPY.play : COPY.pause;
    }

    function requestVideoPlayback() {
        try {
            var playRequest = video.play();
            if (playRequest && playRequest.catch) playRequest.catch(function () { showToast(COPY.tapToPlay); });
        } catch (error) {
            showToast(COPY.tapToPlay);
        }
    }

    if (playPauseBtn) {
        playPauseBtn.addEventListener('click', function () {
            if (video.paused) {
                requestVideoPlayback();
            } else {
                video.pause();
            }
        });
    }
    video.addEventListener('play', updatePlayButton);
    video.addEventListener('pause', updatePlayButton);

    if (fullscreenBtn) {
        fullscreenBtn.addEventListener('click', function () {
            var target = wrap;
            if (!document.fullscreenElement) {
                if (target.requestFullscreen) {
                    var fullscreenRequest = target.requestFullscreen();
                    if (fullscreenRequest && fullscreenRequest.catch) fullscreenRequest.catch(function () {});
                }
            } else if (document.exitFullscreen) {
                var exitRequest = document.exitFullscreen();
                if (exitRequest && exitRequest.catch) exitRequest.catch(function () {});
            }
        });
    }

    function appendPickerRow(container, title, detail, active, onSelect) {
        var row = document.createElement('button');
        row.type = 'button';
        row.className = 'picker-card-row' + (active ? ' active' : '');
        row.style.width = '100%';
        row.style.color = 'inherit';
        row.style.textAlign = 'start';
        var info = document.createElement('div');
        info.className = 'picker-info-box';
        var heading = document.createElement('h4');
        heading.textContent = title;
        info.appendChild(heading);
        if (detail) {
            var description = document.createElement('p');
            description.textContent = detail;
            info.appendChild(description);
        }
        row.appendChild(info);
        row.addEventListener('click', onSelect);
        container.appendChild(row);
        return row;
    }

    function renderServerList() {
        if (!serverListBody) return;
        serverListBody.replaceChildren();
        if (openServerModalBtn) openServerModalBtn.style.display = activeStreams.length > 1 ? 'flex' : 'none';
        activeStreams.forEach(function (stream, index) {
            var label = stream.provider || stream.server_name || stream.name || (COPY.servers + ' ' + (index + 1));
            var detail = stream.type === 'embed' ? '↗' : (isHlsUrl(stream.url) || stream.type === 'hls' ? 'HLS' : 'Direct');
            appendPickerRow(serverListBody, label, detail, index === currentStreamIndex, function () {
                playStreamSource(index);
                serverPickerModal.classList.remove('active');
            });
        });
        if (activeStreams.length === 0) {
            var empty = document.createElement('p');
            empty.textContent = COPY.noSources;
            serverListBody.appendChild(empty);
        }
    }

    function addExternalSubtitleTracks(stream) {
        video.querySelectorAll('track[data-player-track="1"]').forEach(function (track) { track.remove(); });
        if (!stream || !Array.isArray(stream.subtitles)) return;
        stream.subtitles.forEach(function (subtitle) {
            var src = safeSourceUrl(subtitle && (subtitle.url || subtitle.src));
            if (!src) return;
            var track = document.createElement('track');
            track.dataset.playerTrack = '1';
            track.kind = 'subtitles';
            track.src = src;
            track.srclang = String(subtitle.lang || 'und').slice(0, 12);
            track.label = String(subtitle.label || subtitle.language || subtitle.lang || 'Unknown').slice(0, 80);
            track.default = false;
            video.appendChild(track);
            track.addEventListener('load', renderSubtitleOptions);
        });
    }

    function getNativeSubtitleTracks() {
        var result = [];
        if (!video.textTracks) return result;
        for (var i = 0; i < video.textTracks.length; i++) {
            var track = video.textTracks[i];
            if (track.kind === 'subtitles' || track.kind === 'captions') {
                result.push({ type: 'native', id: i, label: track.label || track.language || ('Track ' + (i + 1)), lang: track.language || '' });
            }
        }
        return result;
    }

    function getHlsSubtitleTracks() {
        if (!hls || !hls.subtitleTracks) return [];
        return hls.subtitleTracks.map(function (track, index) {
            return { type: 'hls', id: track.id === undefined ? index : track.id, label: track.name || track.lang || ('Track ' + (index + 1)), lang: track.lang || '' };
        });
    }

    function setSubtitle(trackOption) {
        if (trackOption.type === 'off') {
            if (hls) hls.subtitleTrack = -1;
            if (video.textTracks) {
                for (var i = 0; i < video.textTracks.length; i++) video.textTracks[i].mode = 'disabled';
            }
            return;
        }
        if (trackOption.type === 'hls' && hls) {
            if (video.textTracks) {
                for (var i = 0; i < video.textTracks.length; i++) video.textTracks[i].mode = 'disabled';
            }
            hls.subtitleTrack = Number(trackOption.id);
            return;
        }
        if (trackOption.type === 'native' && video.textTracks) {
            if (hls) hls.subtitleTrack = -1;
            for (var j = 0; j < video.textTracks.length; j++) video.textTracks[j].mode = j === Number(trackOption.id) ? 'showing' : 'disabled';
        }
    }

    function renderSubtitleOptions() {
        if (!subtitleListBody) return;
        subtitleListBody.replaceChildren();
        appendPickerRow(subtitleListBody, COPY.subtitleOff, '', false, function () { setSubtitle({ type: 'off' }); subtitlePickerModal.classList.remove('active'); });
        var tracks = getHlsSubtitleTracks();
        if (tracks.length === 0) tracks = getNativeSubtitleTracks();
        if (tracks.length === 0) {
            var none = document.createElement('p');
            none.textContent = COPY.noSubtitles;
            subtitleListBody.appendChild(none);
        }
        tracks.forEach(function (track) {
            var detail = track.lang ? track.lang.toUpperCase() : '';
            appendPickerRow(subtitleListBody, track.label, detail, false, function () {
                setSubtitle(track);
                subtitlePickerModal.classList.remove('active');
            });
        });
    }

    function attachHlsQualityControls() {
        if (!openQualityModalBtn || !hls || !hls.levels || hls.levels.length < 2) {
            if (openQualityModalBtn) openQualityModalBtn.style.display = 'none';
            return;
        }
        openQualityModalBtn.style.display = 'flex';
        if (currentQualityLabel) {
            var selected = hls.currentLevel >= 0 ? hls.levels[hls.currentLevel] : null;
            currentQualityLabel.textContent = selected && selected.height ? selected.height + 'p' : COPY.availableQuality;
        }
    }

    function renderQualityOptions() {
        if (!qualityListBody || !hls || !hls.levels) return;
        qualityListBody.replaceChildren();
        appendPickerRow(qualityListBody, COPY.availableQuality, '', hls.currentLevel < 0, function () {
            hls.currentLevel = -1;
            if (currentQualityLabel) currentQualityLabel.textContent = COPY.availableQuality;
            qualityPickerModal.classList.remove('active');
        });
        hls.levels.forEach(function (level, index) {
            var label = level.height ? level.height + 'p' : (level.bitrate ? Math.round(level.bitrate / 1000) + ' kbps' : 'Level ' + (index + 1));
            appendPickerRow(qualityListBody, label, '', hls.currentLevel === index, function () {
                hls.currentLevel = index;
                if (currentQualityLabel) currentQualityLabel.textContent = label;
                qualityPickerModal.classList.remove('active');
            });
        });
    }

    function playDirectSource(stream, url) {
        setPlaybackMode('video');
        addExternalSubtitleTracks(stream);
        if (progressBar && IS_VOD) progressBar.style.display = 'block';
        showLoading(COPY.sourceLoading);
        var isHls = stream.type === 'hls' || isHlsUrl(url);
        var attemptIndex = currentStreamIndex;
        var attemptId = mediaAttemptId;
        video.onerror = function () {
            clearTimeout(sourceTimer);
            if (attemptId === mediaAttemptId && attemptIndex === currentStreamIndex && !hls) tryNextSource();
        };
        function handleNativeMetadata() {
            if (nativeLoadHandler) {
                video.removeEventListener('loadedmetadata', nativeLoadHandler);
                nativeLoadHandler = null;
            }
            clearTimeout(sourceTimer);
            hideLoading();
            renderSubtitleOptions();
            attemptResumePlayback();
            requestVideoPlayback();
        }
        function armNativeSource(url) {
            nativeLoadHandler = handleNativeMetadata;
            video.addEventListener('loadedmetadata', nativeLoadHandler, { once: true });
            video.src = url;
            sourceTimer = setTimeout(function () {
                if (attemptId === mediaAttemptId && attemptIndex === currentStreamIndex && video.readyState < 2) tryNextSource();
            }, 20000);
        }
        if (isHls && typeof Hls !== 'undefined' && Hls.isSupported()) {
            video.onerror = null;
            hls = new Hls({ maxBufferLength: 30, liveSyncDuration: 3 });
            hls.on(Hls.Events.MEDIA_ATTACHED, function () { hls.loadSource(url); });
            hls.on(Hls.Events.MANIFEST_PARSED, function () {
                hideLoading();
                attachHlsQualityControls();
                renderSubtitleOptions();
                attemptResumePlayback();
                requestVideoPlayback();
            });
            hls.on(Hls.Events.LEVEL_SWITCHED, attachHlsQualityControls);
            if (Hls.Events.SUBTITLE_TRACKS_UPDATED) hls.on(Hls.Events.SUBTITLE_TRACKS_UPDATED, renderSubtitleOptions);
            hls.on(Hls.Events.ERROR, function (event, data) {
                if (data && data.fatal) tryNextSource();
            });
            hls.attachMedia(video);
            return;
        }
        if (isHls && video.canPlayType('application/vnd.apple.mpegurl')) {
            armNativeSource(url);
            return;
        }
        if (!isHls) {
            armNativeSource(url);
            return;
        }
        showPlaybackError(COPY.streamError);
    }

    function tryNextSource() {
        for (var offset = 1; offset <= activeStreams.length; offset++) {
            var candidate = (currentStreamIndex + offset) % activeStreams.length;
            if (!attemptedStreams[candidate]) {
                showToast(COPY.sourceFailed);
                playStreamSource(candidate, true);
                return;
            }
        }
        showPlaybackError(COPY.streamError);
    }

    function playStreamSource(index, automaticRetry) {
        var stream = activeStreams[index];
        if (!stream) return;
        if (!automaticRetry) attemptedStreams = {};
        attemptedStreams[index] = true;
        var url = safeSourceUrl(stream.url);
        if (!url) {
            stopCurrentMedia();
            setPlaybackMode('none');
            showPlaybackError(COPY.unplayable);
            return;
        }
        currentStreamIndex = index;
        if (currentServerLabel) currentServerLabel.textContent = stream.provider || stream.server_name || stream.name || COPY.servers;
        stopCurrentMedia();
        if (stream.type === 'embed') {
            setPlaybackMode('embed');
            if (openExternalSourceBtn) {
                openExternalSourceBtn.href = url;
                openExternalSourceBtn.dataset.sourceUrl = url;
            }
            if (openExternalSourceBtn) openExternalSourceBtn.style.display = 'flex';
            showLoading(COPY.sourceLoading);
            var loaded = false;
            iframe.onload = function () {
                loaded = true;
                clearTimeout(sourceTimer);
                hideLoading();
                showToast(COPY.sourceLoaded);
            };
            iframe.onerror = function () {
                clearTimeout(sourceTimer);
                tryNextSource();
            };
            iframe.src = url;
            sourceTimer = setTimeout(function () {
                if (!loaded) {
                    tryNextSource();
                }
            }, 12000);
            renderServerList();
            return;
        }
        if (stream.type === 'direct' || stream.type === 'hls') {
            playDirectSource(stream, url);
            renderServerList();
            return;
        }
        if (stream.type === 'torrent') {
            stopCurrentMedia();
            setPlaybackMode('none');
            hideLoading();
            if (openExternalSourceBtn) {
                openExternalSourceBtn.href = url;
                openExternalSourceBtn.style.display = 'flex';
            }
            if (loadingScreen) {
                loadingScreen.innerHTML = 
                    '<div style="max-width:440px; padding:28px 24px; background:linear-gradient(160deg, rgba(255,255,255,0.12), rgba(10,14,24,0.92) 55%); border:1px solid rgba(0,210,255,0.3); border-radius:24px; text-align:center; box-shadow:0 16px 48px rgba(0,0,0,0.85); backdrop-filter:blur(24px); -webkit-backdrop-filter:blur(24px);">' +
                        '<div style="width:60px; height:60px; border-radius:50%; background:rgba(0,210,255,0.15); color:var(--accent); display:flex; align-items:center; justify-content:center; margin:0 auto 16px auto; font-size:1.6rem; box-shadow:0 0 24px var(--accent-glow);"><i class="fas fa-magnet"></i></div>' +
                        '<h3 style="font-size:1.2rem; font-weight:800; color:#fff; margin-bottom:10px;">مصدر تورنت خارجي</h3>' +
                        '<p style="font-size:0.86rem; color:#94a3b8; line-height:1.6; margin-bottom:18px;">هذا المسار يتطلب تطبيق تورنت خارجي. يمكنك تشغيل أحد السيرفرات المباشرة الفائقة السرعة داخل المتصفح مباشرة دون أي تطبيقات.</p>' +
                        '<div style="display:flex; gap:10px; justify-content:center; flex-wrap:wrap;">' +
                            '<button id="switchToDirectBtn" style="display:inline-flex; align-items:center; gap:6px; background:linear-gradient(180deg,rgba(255,255,255,.35),transparent 55%),var(--accent); color:#040d1a; padding:10px 20px; border-radius:12px; font-weight:800; border:none; cursor:pointer; font-size:0.88rem; box-shadow:0 6px 20px var(--accent-glow);"><i class="fas fa-play"></i> تشغيل سيرفر مباشر</button>' +
                            '<a href="' + url + '" style="display:inline-flex; align-items:center; gap:6px; background:rgba(255,255,255,0.1); color:#fff; padding:10px 16px; border-radius:12px; font-weight:700; text-decoration:none; font-size:0.88rem; border:1px solid rgba(255,255,255,0.14);"><i class="fas fa-external-link-alt"></i> فتح المغناطيس</a>' +
                        '</div>' +
                    '</div>';
                loadingScreen.style.display = 'flex';
                var switchBtn = document.getElementById('switchToDirectBtn');
                if (switchBtn) {
                    switchBtn.addEventListener('click', function () {
                        var dirIdx = activeStreams.findIndex(function (s) { return s.type === 'embed' || s.type === 'direct' || s.type === 'hls'; });
                        if (dirIdx >= 0) playStreamSource(dirIdx);
                    });
                }
            }
            renderServerList();
            return;
        }
        showPlaybackError(COPY.unplayable);
    }

    function loadVodSources() {
        showLoading(COPY.loading);
        var query = 'api.php?action=streams&type=' + encodeURIComponent(MEDIA_TYPE) +
            '&tmdb_id=' + TMDB_ID + '&imdb_id=' + encodeURIComponent(IMDB_ID) +
            '&season=' + CURRENT_SEASON + '&episode=' + CURRENT_EPISODE;
        var xhr = new XMLHttpRequest();
        xhr.open('GET', query, true);
        xhr.timeout = 15000;
        xhr.onload = function () {
            try {
                var response = JSON.parse(xhr.responseText);
                var candidates = response && response.success && response.data ? response.data.streams : [];
                activeStreams = (Array.isArray(candidates) ? candidates : []).filter(function (stream) {
                    if (!stream || (stream.type !== 'embed' && stream.type !== 'direct' && stream.type !== 'hls' && stream.type !== 'torrent')) return false;
                    return !!safeSourceUrl(stream.url);
                });
                var seen = {};
                activeStreams = activeStreams.filter(function (stream) {
                    if (seen[stream.url]) return false;
                    seen[stream.url] = true;
                    return true;
                });

                // Prioritize direct playable streams first
                activeStreams.sort(function (a, b) {
                    var aPlayable = (a.type === 'embed' || a.type === 'direct' || a.type === 'hls') ? 1 : 0;
                    var bPlayable = (b.type === 'embed' || b.type === 'direct' || b.type === 'hls') ? 1 : 0;
                    if (a.is_debrid) aPlayable += 2;
                    if (b.is_debrid) bPlayable += 2;
                    return bPlayable - aPlayable;
                });

                renderServerList();
                if (activeStreams.length === 0) {
                    showPlaybackError(response.data && response.data.message ? response.data.message : COPY.noSources);
                    return;
                }

                // Automatically start on the first direct playable stream
                var firstPlayable = activeStreams.findIndex(function (s) {
                    return s.type === 'embed' || s.type === 'direct' || s.type === 'hls';
                });
                playStreamSource(firstPlayable >= 0 ? firstPlayable : 0);
            } catch (error) {
                renderServerList();
                showPlaybackError(COPY.noSources);
            }
        };
        xhr.onerror = function () { renderServerList(); showPlaybackError(COPY.noSources); };
        xhr.ontimeout = function () { renderServerList(); showPlaybackError(COPY.noSources); };
        xhr.send();
    }

    if (IS_VOD) {
        loadVodSources();
    } else {
        renderServerList();
        if (activeStreams.length === 0) {
            showPlaybackError(COPY.noSources);
        } else {
        currentStreamIndex = Math.min(Math.max(INITIAL_STREAM_INDEX, 0), activeStreams.length - 1);
        playStreamSource(currentStreamIndex);
        }
    }

    if (openServerModalBtn && serverPickerModal) openServerModalBtn.addEventListener('click', function () { serverPickerModal.classList.add('active'); });
    if (closeServerModal && serverPickerModal) closeServerModal.addEventListener('click', function () { serverPickerModal.classList.remove('active'); });
    if (openQualityModalBtn && qualityPickerModal) openQualityModalBtn.addEventListener('click', function () { renderQualityOptions(); qualityPickerModal.classList.add('active'); });
    if (closeQualityModal && qualityPickerModal) closeQualityModal.addEventListener('click', function () { qualityPickerModal.classList.remove('active'); });
    if (openSubtitleModalBtn && subtitlePickerModal) openSubtitleModalBtn.addEventListener('click', function () { renderSubtitleOptions(); subtitlePickerModal.classList.add('active'); });
    if (closeSubtitleModal && subtitlePickerModal) closeSubtitleModal.addEventListener('click', function () { subtitlePickerModal.classList.remove('active'); });

    function formatTime(seconds) {
        if (!isFinite(seconds) || seconds < 0) return '0:00';
        var hours = Math.floor(seconds / 3600);
        var minutes = Math.floor((seconds % 3600) / 60);
        var remaining = Math.floor(seconds % 60);
        return hours > 0 ? hours + ':' + String(minutes).padStart(2, '0') + ':' + String(remaining).padStart(2, '0') : minutes + ':' + String(remaining).padStart(2, '0');
    }

    video.addEventListener('timeupdate', function () {
        if (isSeeking || !video.duration || !progressCurrent) return;
        progressCurrent.style.width = (video.currentTime / video.duration * 100) + '%';
        if (timeDisplay && IS_VOD) timeDisplay.textContent = formatTime(video.currentTime) + ' / ' + formatTime(video.duration);
        if (IS_VOD && video.currentTime > 0 && Date.now() - (saveTimer || 0) > 4000) saveProgress();
    });

    function seekTo(event) {
        if (!progressBar || !video.duration || video.style.display === 'none') return;
        var rect = progressBar.getBoundingClientRect();
        var point = event.touches ? event.touches[0].clientX : event.clientX;
        var ratio = Math.max(0, Math.min(1, (point - rect.left) / rect.width));
        progressCurrent.style.width = ratio * 100 + '%';
        video.currentTime = ratio * video.duration;
    }
    if (progressBar) {
        progressBar.addEventListener('mousedown', function (event) { isSeeking = true; seekTo(event); });
        progressBar.addEventListener('touchstart', function (event) { isSeeking = true; seekTo(event); }, { passive: true });
        document.addEventListener('mousemove', function (event) { if (isSeeking) seekTo(event); });
        document.addEventListener('touchmove', function (event) { if (isSeeking) seekTo(event); }, { passive: true });
        document.addEventListener('mouseup', function () { isSeeking = false; });
        document.addEventListener('touchend', function () { isSeeking = false; });
    }

    function saveProgress() {
        if (!IS_VOD || !isFinite(video.duration) || video.duration <= 0) return;
        saveTimer = Date.now();
        var payload = new URLSearchParams({
            media_type: MEDIA_TYPE, tmdb_id: String(TMDB_ID), title: TITLE, poster: POSTER,
            season: String(CURRENT_SEASON), episode: String(CURRENT_EPISODE),
            current_time: String(video.currentTime), duration: String(video.duration)
        });
        var xhr = new XMLHttpRequest();
        xhr.open('POST', 'api.php?action=save_progress', true);
        xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
        xhr.send(payload.toString());
        try {
            var progress = JSON.parse(localStorage.getItem('bitlive_progress') || '{}');
            progress[MEDIA_TYPE + '_' + TMDB_ID + '_' + CURRENT_SEASON + '_' + CURRENT_EPISODE] = {
                current_time: video.currentTime, duration: video.duration, updated_at: Date.now()
            };
            localStorage.setItem('bitlive_progress', JSON.stringify(progress));
        } catch (e) {}
    }

    function updateFavoriteButton() {
        if (!vodFavBtn) return;
        vodFavBtn.classList.toggle('active', IS_FAVORITED);
        var heart = vodFavBtn.querySelector('i');
        if (heart) heart.style.color = IS_FAVORITED ? '#ef4444' : '';
    }

    function guestFavoriteToggle() {
        var key = IS_VOD ? 'bitlive_guest_watchlist' : 'bitlive_guest_favs';
        var entries = [];
        try { entries = JSON.parse(localStorage.getItem(key) || '[]'); } catch (e) {}
        if (!Array.isArray(entries)) entries = [];
        var itemId = IS_VOD ? TMDB_ID : CHANNEL_ID;
        var existing = entries.findIndex(function (item) { return item && item.id == itemId && (!IS_VOD || item.type === MEDIA_TYPE); });
        if (existing >= 0) entries.splice(existing, 1);
        else entries.push(IS_VOD ? { id: TMDB_ID, type: MEDIA_TYPE, title: TITLE, poster: POSTER } : { id: CHANNEL_ID, name: TITLE, cover_image: POSTER, url: window.location.href });
        localStorage.setItem(key, JSON.stringify(entries));
        IS_FAVORITED = existing < 0;
        updateFavoriteButton();
        showToast(IS_FAVORITED ? COPY.favoriteAdded : COPY.favoriteRemoved);
    }

    if (vodFavBtn) {
        if (!IS_FAVORITED && !APP_LOGGED_IN) {
            try {
                var favKey = IS_VOD ? 'bitlive_guest_watchlist' : 'bitlive_guest_favs';
                var favs = JSON.parse(localStorage.getItem(favKey) || '[]');
                IS_FAVORITED = Array.isArray(favs) && favs.some(function (item) { return item && item.id == (IS_VOD ? TMDB_ID : CHANNEL_ID) && (!IS_VOD || item.type === MEDIA_TYPE); });
            } catch (e) {}
            updateFavoriteButton();
        }
        vodFavBtn.addEventListener('click', function () {
            if (!APP_LOGGED_IN) { guestFavoriteToggle(); return; }
            var endpoint = IS_VOD ? 'api.php?action=watchlist' : 'ajax-user.php?action=toggle_favorite';
            var payload = IS_VOD ? new URLSearchParams({ media_type: MEDIA_TYPE, tmdb_id: String(TMDB_ID), title: TITLE, poster: POSTER }) : new URLSearchParams({ channel_id: String(CHANNEL_ID) });
            var xhr = new XMLHttpRequest();
            xhr.open('POST', endpoint, true);
            xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
            xhr.onload = function () {
                try {
                    var response = JSON.parse(xhr.responseText);
                    if (!response.success) return;
                    var data = response.data || {};
                    IS_FAVORITED = IS_VOD ? !!data.watchlisted : !!data.favorited;
                    updateFavoriteButton();
                    showToast(IS_FAVORITED ? COPY.favoriteAdded : COPY.favoriteRemoved);
                } catch (e) {}
            };
            xhr.send(payload.toString());
        });
    }

    function loadEpisodesDrawer() {
        if (!episodesListBody) return;
        episodesListBody.replaceChildren();
        var loading = document.createElement('p');
        loading.textContent = COPY.loadingEpisodes;
        episodesListBody.appendChild(loading);
        var xhr = new XMLHttpRequest();
        xhr.open('GET', 'api.php?action=season_episodes&series_id=' + TMDB_ID + '&season=' + CURRENT_SEASON + '&lang=' + encodeURIComponent(PLAYER_LANG), true);
        xhr.onload = function () {
            var response;
            try { response = JSON.parse(xhr.responseText); } catch (e) { response = null; }
            var episodes = response && response.success && Array.isArray(response.data) ? response.data : [];
            episodesListBody.replaceChildren();
            if (!episodes.length) {
                var empty = document.createElement('p');
                empty.textContent = COPY.noEpisodes;
                episodesListBody.appendChild(empty);
                return;
            }
            var episodeLabels = { ar: 'الحلقة', en: 'Episode', fr: 'Épisode', es: 'Episodio', de: 'Folge', tr: 'Bölüm' };
            episodes.forEach(function (episode) {
                var row = document.createElement('a');
                row.className = 'episode-card-row' + (Number(episode.episode_number) === CURRENT_EPISODE ? ' current' : '');
                row.href = 'player.php?type=series&id=' + TMDB_ID + '&season=' + CURRENT_SEASON + '&episode=' + Number(episode.episode_number) + '&lang=' + encodeURIComponent(PLAYER_LANG);
                if (episode.still) {
                    var image = document.createElement('img');
                    image.src = episode.still;
                    image.className = 'ep-still-img';
                    image.alt = '';
                    row.appendChild(image);
                }
                var details = document.createElement('div');
                details.className = 'ep-info-box';
                var heading = document.createElement('h4');
                heading.textContent = (episodeLabels[PLAYER_LANG] || episodeLabels.en) + ' ' + episode.episode_number + (episode.name ? ': ' + episode.name : '');
                details.appendChild(heading);
                var overview = document.createElement('p');
                overview.textContent = episode.overview || '';
                details.appendChild(overview);
                row.appendChild(details);
                episodesListBody.appendChild(row);
            });
        };
        xhr.onerror = function () {
            episodesListBody.replaceChildren();
            var error = document.createElement('p');
            error.textContent = COPY.noEpisodes;
            episodesListBody.appendChild(error);
        };
        xhr.send();
    }

    if (openEpisodesBtn && episodesSheet) openEpisodesBtn.addEventListener('click', function () { episodesSheet.classList.add('active'); loadEpisodesDrawer(); });
    if (closeEpisodesSheet && episodesSheet) closeEpisodesSheet.addEventListener('click', function () { episodesSheet.classList.remove('active'); });
    if (nextEpBtn) nextEpBtn.addEventListener('click', function () {
        window.location.href = 'player.php?type=series&id=' + TMDB_ID + '&season=' + CURRENT_SEASON + '&episode=' + (CURRENT_EPISODE + 1) + '&lang=' + encodeURIComponent(PLAYER_LANG);
    });

    [serverPickerModal, qualityPickerModal, subtitlePickerModal, episodesSheet].forEach(function (modal) {
        if (modal) modal.addEventListener('click', function (event) { if (event.target === modal) modal.classList.remove('active'); });
    });
})();
</script>
</body>
</html>
