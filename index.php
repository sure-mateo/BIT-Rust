<?php 
require_once __DIR__ . '/config.php'; 
$userLoggedIn = isLoggedIn();
$userEmail = getUserEmail();
$userId = getUserId();
?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no, viewport-fit=cover">
    <title>بت - بث مباشر وأفلام ومسلسلات</title>
    <meta name="description" content="تطبيق البث المباشر للقنوات التلفزيونية والأفلام والمسلسلات بأعلى جودة">
    
    <!-- PWA & Mobile Web App Meta Tags -->
    <meta name="theme-color" content="#06070a">
    <meta name="mobile-web-app-capable" content="yes">
    <meta name="apple-mobile-web-app-capable" content="yes">
    <meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
    <meta name="apple-mobile-web-app-title" content="بت Live">
    <link rel="manifest" href="manifest.json">
    <link rel="apple-touch-icon" href="assets/images/logo.png">
    <link rel="icon" type="image/png" href="assets/images/logo.png">

    <!-- Fonts & Icons -->
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@300;400;600;700;800;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    
    <!-- Dark Glass OS Styling (iOS Dark 26 & HyperOS) -->
    <link rel="stylesheet" href="assets/css/app-glass.css?v=2.1">
</head>
<body data-accent="cyan">

    <!-- Ambient Mesh Glow Background -->
    <div class="app-ambient-glow">
        <div class="ambient-orb ambient-orb-1"></div>
        <div class="ambient-orb ambient-orb-2"></div>
    </div>

    <!-- =============================================================
         1. SPLASH / LOADING SCREEN (شاشة التحميل بشعار التطبيق)
         ============================================================= -->
    <div class="app-splash" id="appSplash">
        <div class="splash-container">
            <div class="splash-logo-wrap">
                <div class="splash-glow-ring"></div>
                <div class="splash-logo-card">
                    <img src="assets/images/logo.png" alt="بت Live" class="splash-logo-img">
                </div>
            </div>
            <h1 class="splash-title">بت Live & Cinema</h1>
            <p class="splash-tagline" data-i18n="app_tagline">بث مباشر فائق الجودة • أفلام ومسلسلات</p>
            <div class="splash-version-badge">
                <i class="fas fa-shield-halved"></i>
                <span>V2.0(Alpha)</span>
            </div>
            <div class="splash-progress-bar">
                <div class="splash-progress-fill"></div>
            </div>
        </div>
    </div>

    <!-- =============================================================
         2. DYNAMIC APP HEADER (شريط التطبيق الزجاجي العلوي)
         ============================================================= -->
    <header class="app-header">
        <a href="javascript:void(0)" class="header-brand" data-action="go-home">
            <div class="header-logo-card">
                <img src="assets/images/logo.png" alt="بت">
            </div>
            <div class="header-title-box">
                <div class="header-app-name">
                    <span data-i18n="app_name">بت</span>
                    <span class="header-live-dot"></span>
                </div>
                <span class="header-status-text">Cinema & Live OS</span>
            </div>
        </a>

        <div class="header-actions">
            <button class="glass-icon-btn" data-action="go-favorites" title="المفضلة وقائمة المشاهدة">
                <i class="fas fa-heart" style="color:var(--danger);"></i>
            </button>
            <?php if ($userLoggedIn): ?>
                <a href="dashboard.php" class="header-user-badge" title="<?= htmlspecialchars($userEmail) ?>">
                    <i class="fas fa-user-circle"></i>
                    <span><?= htmlspecialchars(explode('@', $userEmail)[0]) ?></span>
                </a>
            <?php else: ?>
                <a href="login.php" class="header-user-badge">
                    <i class="fas fa-sign-in-alt"></i>
                    <span data-i18n="settings_login_btn">تسجيل الدخول</span>
                </a>
            <?php endif; ?>
        </div>
    </header>

    <!-- =============================================================
         3. MAIN APP VIEWPORT & SECTIONS (شاشات وأقسام التطبيق)
         ============================================================= -->
    <main class="app-viewport">

        <!-- ---------------------------------------------------------
             VIEW 1: الرئيسية (HOME VIEW)
             --------------------------------------------------------- -->
        <section class="app-view active" id="view-home">
            
            <!-- CONTINUE WATCHING (متابعة المشاهدة وحفظ التقدم) -->
            <div class="continue-watching-wrap" id="continueWatchingWrap" style="display:none; margin-top: 10px;">
                <div class="section-title-wrap">
                    <div class="section-title">
                        <i class="fas fa-play-circle" style="color:var(--accent);"></i>
                        <span data-i18n="section_continue">أكمل متابعتك للمسلسلات والأفلام</span>
                    </div>
                </div>
                <div class="continue-watching-slider" id="continueWatchingSlider"></div>
            </div>

            <!-- Trending Movies Carousel on Home -->
            <div class="section-title-wrap">
                <div class="section-title">
                    <i class="fas fa-fire"></i>
                    <span data-i18n="section_trending_movies">أحدث وأبرز الأفلام</span>
                </div>
                <a href="javascript:void(0)" class="see-all-link" data-action="go-movies">
                    <span data-i18n="see_all">عرض الكل</span>
                    <i class="fas fa-chevron-left"></i>
                </a>
            </div>
            <div class="app-vod-grid" id="homeTrendingMoviesGrid"></div>

            <!-- Featured Live Channels Grid -->
            <div class="section-title-wrap" style="margin-top:28px;">
                <div class="section-title">
                    <i class="fas fa-satellite-dish"></i>
                    <span data-i18n="section_featured">أبرز القنوات المباشرة</span>
                </div>
                <a href="javascript:void(0)" class="see-all-link" data-action="go-channels">
                    <span data-i18n="see_all">عرض الكل</span>
                    <i class="fas fa-chevron-left"></i>
                </a>
            </div>
            <div class="app-channels-grid" id="homeFeaturedGrid"></div>

        </section>

        <!-- ---------------------------------------------------------
             VIEW 2: القنوات (CHANNELS VIEW - LIVE TV)
             --------------------------------------------------------- -->
        <section class="app-view" id="view-channels">
            
            <!-- Sticky Search & Filter Bar -->
            <div class="sticky-filter-toolbar">
                <div class="sticky-filter-row">
                    <div class="glass-search-input-wrap">
                        <i class="fas fa-search search-input-icon"></i>
                        <input type="text" id="searchInput" class="app-search-field" placeholder="ابحث عن اسم القناة..." data-i18n-placeholder="search_placeholder" autocomplete="off">
                        <button class="search-clear-btn" id="searchClearBtn"><i class="fas fa-times"></i></button>
                    </div>
                    <div class="filter-dropdown-wrap">
                        <button class="filter-dropdown-btn" id="channelFilterBtn" type="button" title="التصنيفات">
                            <i class="fas fa-filter"></i>
                            <span id="channelFilterLabel" data-i18n="cat_all">الكل</span>
                            <i class="fas fa-chevron-down" style="font-size:0.65rem;"></i>
                        </button>
                        <div class="filter-dropdown-menu" id="channelFilterMenu"></div>
                    </div>
                </div>

                <!-- Categories Pills -->
                <div class="categories-slider-wrap">
                    <div class="categories-pills-row" id="categoryTabs"></div>
                </div>
            </div>

            <!-- Meta info row -->
            <div class="channels-meta-row">
                <span id="resultCount">...</span>
                <span><i class="fas fa-signal" style="color:var(--accent);"></i> iptv-org Live Streams</span>
            </div>

            <!-- Grid -->
            <div class="app-channels-grid" id="channelsGrid"></div>

            <!-- Empty State -->
            <div class="glass-empty-box" id="emptyState" style="display:none;">
                <div class="empty-icon-wrap"><i class="fas fa-satellite-dish"></i></div>
                <h3 class="empty-title" data-i18n="no_channels">لا توجد قنوات مطابقة لبحثك</h3>
                <p class="empty-sub">حاول تغيير كلمة البحث أو اختيار تصنيف آخر</p>
            </div>

            <!-- Loading Spinner -->
            <div class="glass-empty-box" id="loadingIndicator" style="display:none; padding: 24px;">
                <i class="fas fa-spinner fa-spin" style="font-size: 1.5rem; color: var(--accent); margin-bottom: 8px;"></i>
                <p data-i18n="loading_more">جاري تحميل المزيد...</p>
            </div>

            <!-- End of list -->
            <div class="glass-empty-box" id="endMessage" style="display:none; padding: 18px; margin-top: 14px;">
                <p style="color: var(--text-muted); font-size: 0.85rem;"><i class="fas fa-check-circle" style="color: var(--success);"></i> <span data-i18n="all_loaded">تم تحميل جميع القنوات</span></p>
            </div>

            <!-- Infinite scroll sentinel -->
            <div id="loadMoreSentinel" style="height: 1px;"></div>

        </section>

        <!-- ---------------------------------------------------------
             VIEW 3: أفلام (MOVIES VIEW)
             --------------------------------------------------------- -->
        <section class="app-view" id="view-movies">
            
            <!-- Sticky Search & Filter Toolbar -->
            <div class="sticky-filter-toolbar">
                <div class="sticky-filter-row">
                    <div class="glass-search-input-wrap">
                        <i class="fas fa-search search-input-icon"></i>
                        <input type="text" id="movieSearchInput" class="app-search-field" placeholder="ابحث عن اسم الفيلم..." data-i18n-placeholder="search_movie_placeholder" autocomplete="off">
                    </div>
                    <div class="filter-dropdown-wrap">
                        <button class="filter-dropdown-btn" id="movieFilterBtn" type="button" title="التصنيف">
                            <i class="fas fa-layer-group"></i>
                            <span id="movieFilterLabel" data-i18n="filter_popular">الأكثر رواجاً</span>
                            <i class="fas fa-chevron-down" style="font-size:0.65rem;"></i>
                        </button>
                        <div class="filter-dropdown-menu" id="movieFilterMenu">
                            <div class="filter-menu-item active" data-sub="popular"><i class="fas fa-fire"></i> <span data-i18n="filter_popular">الأكثر رواجاً</span></div>
                            <div class="filter-menu-item" data-sub="top_rated"><i class="fas fa-star"></i> <span data-i18n="filter_top_rated">الأعلى تقييماً</span></div>
                            <div class="filter-menu-item" data-sub="trending"><i class="fas fa-chart-line"></i> <span data-i18n="filter_trending">تريند الأسبوع</span></div>
                        </div>
                    </div>
                </div>

                <!-- Movie Category Switcher (Popular / Top Rated / Trending) -->
                <div class="categories-slider-wrap">
                    <div class="categories-pills-row" id="movieCategoryTabs">
                        <button class="cat-pill active" data-sub="popular"><i class="fas fa-fire"></i> <span data-i18n="filter_popular">الأكثر رواجاً</span></button>
                        <button class="cat-pill" data-sub="top_rated"><i class="fas fa-star"></i> <span data-i18n="filter_top_rated">الأعلى تقييماً</span></button>
                        <button class="cat-pill" data-sub="trending"><i class="fas fa-chart-line"></i> <span data-i18n="filter_trending">تريند الأسبوع</span></button>
                    </div>
                </div>

                <!-- Movie Genres Pills -->
                <div class="categories-slider-wrap" style="margin-top:-6px;">
                    <div class="categories-pills-row" id="movieGenresRow"></div>
                </div>
            </div>

            <!-- Movies Grid -->
            <div class="app-vod-grid" id="moviesGrid"></div>

            <!-- Infinite scroll sentinel for movies -->
            <div id="loadMoreMoviesSentinel" style="height: 1px;"></div>

        </section>

        <!-- ---------------------------------------------------------
             VIEW 4: مسلسلات (SERIES VIEW)
             --------------------------------------------------------- -->
        <section class="app-view" id="view-series">
            
            <!-- Sticky Search & Filter Toolbar -->
            <div class="sticky-filter-toolbar">
                <div class="sticky-filter-row">
                    <div class="glass-search-input-wrap">
                        <i class="fas fa-search search-input-icon"></i>
                        <input type="text" id="seriesSearchInput" class="app-search-field" placeholder="ابحث عن اسم المسلسل..." data-i18n-placeholder="search_series_placeholder" autocomplete="off">
                    </div>
                    <div class="filter-dropdown-wrap">
                        <button class="filter-dropdown-btn" id="seriesFilterBtn" type="button" title="التصنيف">
                            <i class="fas fa-layer-group"></i>
                            <span id="seriesFilterLabel" data-i18n="filter_popular">الأكثر رواجاً</span>
                            <i class="fas fa-chevron-down" style="font-size:0.65rem;"></i>
                        </button>
                        <div class="filter-dropdown-menu" id="seriesFilterMenu">
                            <div class="filter-menu-item active" data-sub="popular"><i class="fas fa-fire"></i> <span data-i18n="filter_popular">الأكثر رواجاً</span></div>
                            <div class="filter-menu-item" data-sub="top_rated"><i class="fas fa-star"></i> <span data-i18n="filter_top_rated">الأعلى تقييماً</span></div>
                            <div class="filter-menu-item" data-sub="trending"><i class="fas fa-chart-line"></i> <span data-i18n="filter_trending">تريند الأسبوع</span></div>
                        </div>
                    </div>
                </div>

                <!-- Series Category Tabs -->
                <div class="categories-slider-wrap">
                    <div class="categories-pills-row" id="seriesCategoryTabs">
                        <button class="cat-pill active" data-sub="popular"><i class="fas fa-fire"></i> <span data-i18n="filter_popular">الأكثر رواجاً</span></button>
                        <button class="cat-pill" data-sub="top_rated"><i class="fas fa-star"></i> <span data-i18n="filter_top_rated">الأعلى تقييماً</span></button>
                        <button class="cat-pill" data-sub="trending"><i class="fas fa-chart-line"></i> <span data-i18n="filter_trending">تريند الأسبوع</span></button>
                    </div>
                </div>

                <!-- Series Genres Pills -->
                <div class="categories-slider-wrap" style="margin-top:-6px;">
                    <div class="categories-pills-row" id="seriesGenresRow"></div>
                </div>
            </div>

            <!-- Series Grid -->
            <div class="app-vod-grid" id="seriesGrid"></div>

            <!-- Infinite scroll sentinel for series -->
            <div id="loadMoreSeriesSentinel" style="height: 1px;"></div>

        </section>

        <!-- ---------------------------------------------------------
             VIEW 5: المفضلة وقائمة المشاهدة (FAVORITES & WATCHLIST)
             --------------------------------------------------------- -->
        <section class="app-view" id="view-favorites">
            
            <div class="favorites-header-banner">
                <div>
                    <h3 style="font-size: 1.25rem; font-weight: 800; margin-bottom: 4px;" data-i18n="fav_title">مكتبتي الشخصية</h3>
                    <p style="font-size: 0.82rem; color: var(--text-muted);">القنوات المفضلة وقائمة الأفلام والمسلسلات لاحقاً</p>
                </div>
            </div>

            <!-- Filter Switch between Channels & Watchlist -->
            <div class="categories-slider-wrap">
                <div class="categories-pills-row" id="favSubTabs">
                    <button class="cat-pill active" data-sub="channels"><i class="fas fa-tv"></i> <span>القنوات المفضلة</span></button>
                    <button class="cat-pill" data-sub="vod"><i class="fas fa-bookmark"></i> <span>قائمة المشاهدة (Watchlist)</span></button>
                </div>
            </div>

            <!-- Channels Favorites Grid -->
            <div class="app-channels-grid" id="favoritesGrid"></div>

            <!-- VOD Watchlist Grid -->
            <div class="app-vod-grid" id="watchlistGrid" style="display:none;"></div>

            <div class="glass-empty-box" id="favoritesEmpty" style="display:none;">
                <div class="empty-icon-wrap"><i class="far fa-heart"></i></div>
                <h3 class="empty-title" data-i18n="fav_empty_title">قائمتك فارغة حالياً</h3>
                <p class="empty-sub" data-i18n="fav_empty_desc" style="max-width: 420px; margin: 0 auto 18px auto;">
                    اضغط على رمز القلب في أي قناة أو فيلم أو مسلسل لإضافته إلى مكتبتك الخاصة.
                </p>
            </div>

        </section>

        <!-- ---------------------------------------------------------
             VIEW 6: الإعدادات (SETTINGS VIEW)
             --------------------------------------------------------- -->
        <section class="app-view" id="view-settings">
            
            <div class="settings-container">
                
                <!-- Profile / User Card -->
                <div class="settings-profile-card">
                    <div class="profile-avatar-circle">
                        <i class="fas <?= $userLoggedIn ? 'fa-user-check' : 'fa-user-shield' ?>"></i>
                    </div>
                    <div class="profile-info" style="flex:1;">
                        <?php if ($userLoggedIn): ?>
                            <h3><?= htmlspecialchars($userEmail) ?></h3>
                            <p data-i18n="settings_account_user">مستخدم مسجل</p>
                        <?php else: ?>
                            <h3 data-i18n="settings_account_guest">زائر (غير مسجل)</h3>
                            <p data-i18n="settings_account_guest_sub">سجل دخولك لحفظ بياناتك سحابياً</p>
                        <?php endif; ?>
                    </div>
                    <?php if ($userLoggedIn): ?>
                        <a href="logout.php" class="glass-action-btn btn-secondary-glass" style="padding: 8px 14px; font-size: 0.8rem; color: var(--danger);">
                            <i class="fas fa-sign-out-alt"></i>
                            <span data-i18n="settings_logout_btn">خروج</span>
                        </a>
                    <?php else: ?>
                        <a href="login.php" class="glass-action-btn btn-primary-glass" style="padding: 8px 14px; font-size: 0.8rem;">
                            <i class="fas fa-sign-in-alt"></i>
                            <span data-i18n="settings_login_btn">دخول</span>
                        </a>
                    <?php endif; ?>
                </div>

                <!-- Group 1: Appearance & Language -->
                <div class="settings-group-label" data-i18n="group_appearance">المظهر واللغة</div>
                <div class="settings-card-group">
                    
                    <!-- Language Row (Dropdown) -->
                    <div class="settings-item-row">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-blue">
                                <i class="fas fa-globe"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4 data-i18n="setting_lang">لغة التطبيق</h4>
                                <span>العربية / English / Français / Español / Deutsch / Türkçe</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <div class="glass-select-wrap">
                                <select id="appLangSelect" class="glass-dropdown-select">
                                    <option value="ar">🇸🇦 العربية</option>
                                    <option value="en">🇬🇧 English</option>
                                    <option value="fr">🇫🇷 Français</option>
                                    <option value="es">🇪🇸 Español</option>
                                    <option value="de">🇩🇪 Deutsch</option>
                                    <option value="tr">🇹🇷 Türkçe</option>
                                </select>
                                <i class="fas fa-chevron-down glass-select-arrow"></i>
                            </div>
                        </div>
                    </div>

                </div>

                <!-- Group 2: Stream Source / Torrentio Manifest -->
                <div class="settings-group-label" data-i18n="group_providers">مصدر الأفلام والمسلسلات (Stremio / Torrentio)</div>
                <div class="settings-card-group">
                    <?php if ($userLoggedIn): 
                        $currentUserSource = getUserStreamSource($userId);
                    ?>
                    <div class="settings-item-row" style="flex-direction:column; align-items:stretch; gap:12px; padding:16px;">
                        <div style="display:flex; justify-content:space-between; align-items:center; width:100%;">
                            <div class="settings-item-start">
                                <div class="settings-icon-bubble icon-bubble-blue">
                                    <i class="fas fa-plug"></i>
                                </div>
                                <div class="settings-text-meta">
                                    <h4>مصدر البث المربوط بحسابك</h4>
                                    <span id="settingsSourceStatusText"><?= !empty($currentUserSource) ? 'المصدر متصل ومربوط بحسابك 🟢' : 'لم يتم إضافة مصدر بعد 🔴' ?></span>
                                </div>
                            </div>
                            <a href="dashboard.php?tab=stream-source" class="glass-action-btn btn-secondary-glass" style="padding:6px 14px; font-size:0.8rem;">
                                <i class="fas fa-sliders-h"></i> التعليمات كاملة
                            </a>
                        </div>
                        <div style="display:flex; gap:8px; width:100%; flex-wrap:wrap;">
                            <input type="url" id="quickSourceInput" class="app-search-field" style="flex:1; min-width:240px; direction:ltr; text-align:left; font-size:0.85rem;" 
                                   placeholder="https://torrentio.strem.fun/.../manifest.json" 
                                   value="<?= htmlspecialchars($currentUserSource) ?>">
                            <button type="button" id="quickSaveSourceBtn" class="glass-action-btn btn-primary-glass" style="padding:8px 18px; font-size:0.82rem;">
                                <i class="fas fa-save"></i> حفظ
                            </button>
                            <button type="button" id="quickTestSourceBtn" class="glass-action-btn btn-secondary-glass" style="padding:8px 14px; font-size:0.82rem;">
                                <i class="fas fa-vial"></i> اختبار
                            </button>
                        </div>
                        <div id="quickSourceNotice" style="display:none; font-size:0.8rem; padding:8px 12px; border-radius:8px;"></div>
                        <div style="font-size:0.78rem; color:var(--text-muted); line-height:1.5;">
                            📌 للحصول على الرابط: ادخل <a href="https://stremio-addons.net/addons/torrentio" target="_blank" style="color:var(--accent); text-decoration:underline;">Torrentio</a> ثم اضغط السهم بجانب INSTALL ثم Copy manifest URL.
                        </div>
                    </div>
                    <?php else: ?>
                    <div class="settings-item-row">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-green">
                                <i class="fas fa-plug"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4>مصدر تشغيل مخصص (Stremio / Torrentio)</h4>
                                <span>سجل دخولك لربط مصدر الأفلام والمسلسلات بحسابك والاستمتاع بالمشاهدة الدائمة.</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <a href="login.php" class="glass-action-btn btn-primary-glass" style="padding: 6px 14px; font-size: 0.8rem;">
                                <i class="fas fa-sign-in-alt"></i> دخول
                            </a>
                        </div>
                    </div>
                    <?php endif; ?>
                </div>

                <!-- Group 3: About & Legal -->
                <div class="settings-group-label" data-i18n="group_about">عن التطبيق والشروط</div>
                <div class="settings-card-group">
                    
                    <!-- Terms of Service Row -->
                    <div class="settings-item-row" id="openTermsBtn">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-amber">
                                <i class="fas fa-file-contract"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4 data-i18n="setting_terms">شروط المستخدم وسياسة الخدمة</h4>
                                <span data-i18n="setting_terms_desc">إخلاء المسؤولية وحقوق الملكية</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <i class="fas fa-chevron-left" style="color: var(--text-muted); font-size: 0.85rem;"></i>
                        </div>
                    </div>

                    <!-- Version Row -->
                    <div class="settings-item-row">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-green">
                                <i class="fas fa-code-branch"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4 data-i18n="setting_version">إصدار التطبيق</h4>
                                <span>بت Live Dark Glass Hybrid</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <span class="app-version-pill">
                                <i class="fas fa-check-circle version-check-icon"></i>
                                <span>V2.0(Alpha)</span>
                            </span>
                        </div>
                    </div>

                    <!-- Install PWA App Row -->
                    <div class="settings-item-row" id="installAppRow" style="display:none;">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-blue">
                                <i class="fas fa-download"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4 data-i18n="setting_install">تثبيت التطبيق على الشاشة</h4>
                                <span data-i18n="setting_install_desc">تشغيل التطبيق كبرنامج أصيل في جهازك</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <i class="fas fa-arrow-down" style="color: var(--accent); font-size: 0.9rem;"></i>
                        </div>
                    </div>

                </div>

                <!-- Group 4: Storage & Data -->
                <div class="settings-group-label" data-i18n="group_storage">التخزين والبيانات</div>
                <div class="settings-card-group">
                    <div class="settings-item-row" id="clearCacheBtn">
                        <div class="settings-item-start">
                            <div class="settings-icon-bubble icon-bubble-red">
                                <i class="fas fa-trash-can"></i>
                            </div>
                            <div class="settings-text-meta">
                                <h4 data-i18n="setting_cache">مسح الذاكرة المؤقتة</h4>
                                <span data-i18n="setting_cache_desc">إعادة تحميل وتحديث بيانات القنوات والأفلام</span>
                            </div>
                        </div>
                        <div class="settings-item-end">
                            <i class="fas fa-rotate" style="color: var(--text-muted); font-size: 0.85rem;"></i>
                        </div>
                    </div>
                </div>

            </div>

        </section>

    </main>

    <!-- =============================================================
         4. FLOATING POP-UP BOTTOM BAR (شريط التبديل السفلي المنبثق)
         ============================================================= -->
    <div class="app-bottom-bar-wrap">
        <nav class="app-floating-bottom-bar" id="floatingBottomNav" style="width: min(480px, calc(100% - 24px));">
            
            <!-- Home -->
            <button class="nav-item-btn active" data-tab="home" aria-label="الرئيسية">
                <i class="fas fa-home"></i>
                <span class="nav-item-label" data-i18n="nav_home">الرئيسية</span>
                <span class="nav-active-pill-glow"></span>
            </button>

            <!-- Channels -->
            <button class="nav-item-btn" data-tab="channels" aria-label="القنوات">
                <i class="fas fa-tv"></i>
                <span class="nav-item-label" data-i18n="nav_channels">القنوات</span>
                <span class="nav-active-pill-glow"></span>
            </button>

            <!-- Movies -->
            <button class="nav-item-btn" data-tab="movies" aria-label="أفلام">
                <i class="fas fa-film"></i>
                <span class="nav-item-label" data-i18n="nav_movies">أفلام</span>
                <span class="nav-active-pill-glow"></span>
            </button>

            <!-- Series -->
            <button class="nav-item-btn" data-tab="series" aria-label="مسلسلات">
                <i class="fas fa-clapperboard"></i>
                <span class="nav-item-label" data-i18n="nav_series">مسلسلات</span>
                <span class="nav-active-pill-glow"></span>
            </button>

            <!-- Settings -->
            <button class="nav-item-btn" data-tab="settings" aria-label="الإعدادات">
                <i class="fas fa-gear"></i>
                <span class="nav-item-label" data-i18n="nav_settings">الإعدادات</span>
                <span class="nav-active-pill-glow"></span>
            </button>

        </nav>
    </div>

    <!-- =============================================================
         5. VOD DETAILS MODAL SHEET (تفاصيل الفيلم / المسلسل وقائمة الحلقات)
         ============================================================= -->
    <div class="vod-details-overlay" id="vodDetailsModal">
        <div class="vod-details-sheet" id="vodDetailsSheet">
            <div class="vod-sheet-hero" id="vodSheetHero">
                <div class="vod-sheet-hero-gradient"></div>
                <button class="vod-sheet-close-btn" id="closeVodModalBtn"><i class="fas fa-times"></i></button>
                <div style="position:relative; z-index:5;">
                    <span class="vod-rating-badge" id="vodModalRating" style="position:static; margin-bottom:6px; display:inline-flex;"></span>
                    <h2 style="font-size:1.45rem; font-weight:900; line-height:1.2; margin-bottom:4px;" id="vodModalTitle"></h2>
                    <span style="font-size:0.8rem; color:#94a3b8; font-weight:700;" id="vodModalYear"></span>
                </div>
            </div>
            <div class="vod-sheet-body">
                <div class="vod-genres-row" id="vodModalGenres"></div>
                <div style="display:flex; align-items:center; gap:10px; flex-wrap:wrap;">
                    <a href="javascript:void(0)" class="glass-action-btn btn-primary-glass" id="vodModalPlayBtn" style="padding:10px 22px;">
                        <i class="fas fa-play"></i> <span data-i18n="btn_watch">مشاهدة الآن</span>
                    </a>
                    <button class="glass-action-btn btn-secondary-glass" id="vodModalWatchlistBtn" style="padding:10px 18px;">
                        <i class="far fa-bookmark"></i> <span data-i18n="btn_watchlist">قائمة المشاهدة</span>
                    </button>
                </div>
                <div>
                    <h4 style="font-size:0.95rem; font-weight:800; margin-bottom:6px;">القصة</h4>
                    <p class="vod-overview-text" id="vodModalOverview"></p>
                </div>

                <!-- Season selector and episode list (for Series) -->
                <div id="vodSeasonsContainer" style="display:none; margin-top:16px;">
                    <div class="seasons-header-bar">
                        <div class="seasons-section-title">
                            <i class="fas fa-layer-group" style="color:var(--accent);"></i>
                            <span>المواسم والحلقات</span>
                        </div>
                    </div>
                    <!-- Modern Horizontal Season Pills Slider -->
                    <div class="season-pills-slider" id="vodSeasonTabs"></div>
                    <select class="season-selector-select" id="vodSeasonSelect" style="display:none;"></select>
                    <!-- Modern Grid/List of Episodes -->
                    <div class="modern-episodes-grid" id="vodEpisodesList"></div>
                </div>
            </div>
        </div>
    </div>

    <!-- =============================================================
         6. TERMS OF SERVICE MODAL (نافذة شروط المستخدم الزجاجية)
         ============================================================= -->
    <div class="glass-modal-overlay" id="termsModal">
        <div class="glass-modal-card">
            <div class="glass-modal-header">
                <div class="glass-modal-title">
                    <i class="fas fa-file-shield" style="color: var(--accent);"></i>
                    <span data-i18n="terms_modal_title">شروط المستخدم وسياسة الاستخدام</span>
                </div>
                <button class="glass-modal-close" id="closeTermsModal" aria-label="إغلاق">
                    <i class="fas fa-times"></i>
                </button>
            </div>
            <div class="glass-modal-body">
                <h4 data-i18n="terms_h1">1. إخلاء المسؤولية القانونية</h4>
                <p data-i18n="terms_p1">
                    منصة 'بت Live' هي منصة برمجية وأداة وسائط متعددة لعرض روابط البث المتاحة علناً على شبكة الإنترنت وتوفير بيانات الأفلام والمسلسلات عبر TMDB ومزودات البحث. التطبيق لا يستضيف أي ملفات وسائط على سيرفراته الخاصة.
                </p>

                <h4 data-i18n="terms_h2">2. الاستخدام العادل والشخصي</h4>
                <p data-i18n="terms_p2">
                    يتم استخدام الخدمة للأغراض الشخصية غير التجارية. يتحمل المستخدم المسؤولية الكاملة عن طبيعة المحتوى الذي يختاره والمشاهدات التي يقوم بها.
                </p>

                <h4 data-i18n="terms_h3">3. استقرار البث والجودة ومزود Torrentio</h4>
                <p data-i18n="terms_p3">
                    تعتمد جودة البث وسرعته على المصادر الخارجية وسرعة اتصال الإنترنت لدى المستخدم وتوفر المزودات. لا نضمن استمرار أي بث خارجي بدون انقطاع.
                </p>

                <h4 data-i18n="terms_h4">4. التحديثات وإصدار Alpha</h4>
                <p data-i18n="terms_p4">
                    هذا الإصدار V2.0(Alpha) هو إصدار تطبيقي متطور يتم تحديثه دورياً لتحسين تجربة المستخدم وإضافة المزيد من الميزات والتوافقية مع كافة الأجهزة.
                </p>
            </div>
            <div class="glass-modal-footer">
                <button class="glass-action-btn btn-primary-glass" onclick="document.getElementById('termsModal').classList.remove('active');">
                    <i class="fas fa-check"></i>
                    <span data-i18n="btn_close">فهمت وأوافق</span>
                </button>
            </div>
        </div>
    </div>

    <!-- =============================================================
         7. TOAST NOTIFICATION (DYNAMIC ISLAND PILL)
         ============================================================= -->
    <div class="app-toast-pill" id="appToast">
        <i class="fas fa-bell"></i>
        <span class="toast-text"></span>
    </div>

    <!-- Application Backend Data -->
    <script>
        var APP_USER = <?= $userLoggedIn ? 'true' : 'false' ?>;
        var APP_USER_ID = <?= (int)$userId ?>;
        // Failsafe to guarantee splash screen always hides
        setTimeout(function() {
            var s = document.getElementById('appSplash');
            if (s && s.style.display !== 'none') {
                s.classList.add('fade-out');
                setTimeout(function() { s.style.display = 'none'; }, 600);
            }
        }, 2200);
    </script>

    <!-- App Core Engine -->
    <script src="assets/js/app-core.js?v=2.2"></script>
</body>
</html>
