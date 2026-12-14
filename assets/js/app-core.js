/**
 * بت Live & Cinema - App Core Engine (V2.0 Alpha)
 * iOS 26 & HyperOS Dark Glass Architecture
 * Integrates Live TV, Movies, Series, Continue Watching, TMDB & Providers
 */

(function () {
  'use strict';

  // -------------------------------------------------------------
  // CONFIG & STATE
  // -------------------------------------------------------------
  var LOGGED_IN = typeof APP_USER !== 'undefined' && APP_USER === true;
  var USER_ID = typeof APP_USER_ID !== 'undefined' ? APP_USER_ID : 0;
  
  var state = {
    activeTab: 'home',
    lang: localStorage.getItem('bitlive_lang') || 'ar',
    accent: localStorage.getItem('bitlive_accent') || 'cyan',
    
    // Channels State
    category: 'all',
    search: '',
    page: 1,
    perPage: 24,
    hasMore: true,
    loading: false,
    channels: [],
    categories: [],

    // Movies State
    movieCategory: 'popular',
    movieGenre: null,
    movieSearch: '',
    moviePage: 1,
    movieHasMore: true,
    movieLoading: false,
    movies: [],

    // Series State
    seriesCategory: 'popular',
    seriesGenre: null,
    seriesSearch: '',
    seriesPage: 1,
    seriesHasMore: true,
    seriesLoading: false,
    series: [],

    // Library State
    favSubTab: 'channels',
    guestFavorites: JSON.parse(localStorage.getItem('bitlive_guest_favs') || '[]'),
    guestWatchlist: JSON.parse(localStorage.getItem('bitlive_guest_watchlist') || '[]'),
    
    deferredPrompt: null
  };

  // -------------------------------------------------------------
  // INTERNATIONALIZATION (AR / EN)
  // -------------------------------------------------------------
  var I18N = {
    ar: {
      app_name: "بت",
      app_tagline: "بث مباشر فائق الجودة • أفلام ومسلسلات",
      nav_home: "الرئيسية",
      nav_channels: "القنوات",
      nav_movies: "أفلام",
      nav_series: "مسلسلات",
      nav_favorites: "المفضلة",
      nav_settings: "الإعدادات",
      
      hero_badge: "بث مباشر وسينما فورية",
      hero_title: "عالم الترفيه المتكامل بين يديك",
      hero_desc: "تصفح القنوات المباشرة ومعلومات الأفلام والمسلسلات. يعتمد تشغيل المحتوى وجودته على توفر المصادر الخارجية.",
      btn_explore: "تصفح القنوات",
      btn_movies: "أفلام ومسلسلات",
      btn_favorites: "قائمتي المفضلة",
      btn_watch: "مشاهدة الآن",
      btn_watchlist: "قائمة المشاهدة",
      
      stat_channels: "قناة نشطة",
      stat_vod: "سينما VOD",
      stat_servers: "مصادر خارجية",
      stat_quality: "الجودة حسب المصدر",
      
      section_continue: "متابعة المشاهدة",
      section_categories: "التصنيفات المميزة",
      section_featured: "أبرز القنوات المباشرة",
      section_trending_movies: "أحدث وأبرز الأفلام",
      section_all_channels: "دليل القنوات",
      see_all: "عرض الكل",
      cat_all: "الكل",
      
      filter_popular: "الأكثر رواجاً",
      filter_top_rated: "الأعلى تقييماً",
      filter_trending: "تريند الأسبوع",
      
      search_placeholder: "ابحث عن اسم القناة...",
      search_movie_placeholder: "ابحث عن اسم الفيلم...",
      search_series_placeholder: "ابحث عن اسم المسلسل...",
      channels_count: "قناة متاحة",
      loading_more: "جاري تحميل المزيد...",
      all_loaded: "تم تحميل جميع القنوات",
      no_channels: "لا توجد نتائج مطابقة لبحثك",
      
      fav_title: "مكتبتي الشخصية",
      fav_empty_title: "قائمتك فارغة حالياً",
      fav_empty_desc: "اضغط على رمز القلب في أي قناة أو فيلم أو مسلسل لإضافته إلى مكتبتك الخاصة.",
      
      settings_title: "الإعدادات والخيارات",
      settings_account_guest: "زائر (غير مسجل)",
      settings_account_user: "مستخدم مسجل",
      settings_account_guest_sub: "سجل دخولك لحفظ بياناتك سحابياً",
      settings_login_btn: "تسجيل الدخول",
      settings_logout_btn: "تسجيل الخروج",
      
      group_appearance: "المظهر واللغة",
      setting_lang: "لغة التطبيق",
      setting_accent: "لون التوهج (Accent)",
      group_providers: "مصادر التشغيل",
      setting_provider_title: "مصادر تشغيل خارجية",
      setting_provider_desc: "قد لا تعمل بعض الروابط؛ الجودة والترجمة يحددهما المصدر نفسه.",
      setting_provider_status: "مصادر خارجية",
      
      group_about: "عن التطبيق والشروط",
      setting_terms: "شروط المستخدم وسياسة الخدمة",
      setting_terms_desc: "إخلاء المسؤولية وحقوق الملكية",
      setting_version: "إصدار التطبيق",
      setting_version_status: "أحدث إصدار V2.0(Alpha)",
      setting_install: "تثبيت التطبيق على الشاشة",
      setting_install_desc: "تشغيل التطبيق كبرنامج أصيل في جهازك",
      
      group_storage: "التخزين والبيانات",
      setting_cache: "مسح الذاكرة المؤقتة",
      setting_cache_desc: "إعادة تحميل وتحديث بيانات القنوات والأفلام",
      cache_cleared: "تم مسح الذاكرة وتحديث التطبيق",
      
      terms_modal_title: "شروط المستخدم وسياسة الاستخدام",
      terms_h1: "1. إخلاء المسؤولية القانونية",
      terms_p1: "منصة 'بت Live' هي منصة برمجية وأداة وسائط متعددة لعرض روابط البث المتاحة علناً على شبكة الإنترنت وتوفير بيانات الأفلام والمسلسلات عبر TMDB ومزودات البحث. التطبيق لا يستضيف أي ملفات وسائط على سيرفراته الخاصة.",
      terms_h2: "2. الاستخدام العادل والشخصي",
      terms_p2: "يتم استخدام الخدمة للأغراض الشخصية غير التجارية. يتحمل المستخدم المسؤولية الكاملة عن طبيعة المحتوى الذي يختاره والمشاهدات التي يقوم بها.",
      terms_h3: "3. استقرار البث والجودة ومزود Torrentio",
      terms_p3: "تعتمد جودة البث وسرعته على المصادر الخارجية وسرعة اتصال الإنترنت لدى المستخدم وتوفر المزودات. لا نضمن استمرار أي بث خارجي بدون انقطاع.",
      terms_h4: "4. التحديثات وإصدار Alpha",
      terms_p4: "هذا الإصدار V2.0(Alpha) هو إصدار تطبيقي متطور يتم تحديثه دورياً لتحسين تجربة المستخدم وإضافة المزيد من الميزات والتوافقية مع كافة الأجهزة.",
      btn_close: "إغلاق",
      
      toast_fav_added: "تمت الإضافة للمفضلة ❤️",
      toast_fav_removed: "تم الحذف من المفضلة",
      toast_watchlist_added: "تمت الإضافة لقائمة المشاهدة 🔖",
      toast_watchlist_removed: "تم الحذف من قائمة المشاهدة",
      toast_lang_changed: "تم تغيير لغة التطبيق بنجاح",
      toast_installed: "تم تثبيت التطبيق بنجاح"
    },
    en: {
      app_name: "Bit",
      app_tagline: "Ultra HD Live Streaming • Movies & Series",
      nav_home: "Home",
      nav_channels: "Channels",
      nav_movies: "Movies",
      nav_series: "Series",
      nav_favorites: "Library",
      nav_settings: "Settings",
      
      hero_badge: "Live Streams & Instant Cinema",
      hero_title: "Complete Entertainment Universe",
      hero_desc: "Browse live channels and movie and series information. Playback and quality depend on external source availability.",
      btn_explore: "Browse Channels",
      btn_movies: "Movies & Series",
      btn_favorites: "My Library",
      btn_watch: "Watch Now",
      btn_watchlist: "Watchlist",
      
      stat_channels: "Active Channels",
      stat_vod: "VOD Cinema",
      stat_servers: "External sources",
      stat_quality: "Source-dependent quality",
      
      section_continue: "Continue Watching",
      section_categories: "Featured Categories",
      section_featured: "Top Live Channels",
      section_trending_movies: "Trending Movies",
      section_all_channels: "Channels Directory",
      see_all: "See All",
      cat_all: "All",
      
      filter_popular: "Popular",
      filter_top_rated: "Top Rated",
      filter_trending: "Trending",
      
      search_placeholder: "Search channels...",
      search_movie_placeholder: "Search movies...",
      search_series_placeholder: "Search TV series...",
      channels_count: "Channels available",
      loading_more: "Loading more...",
      all_loaded: "All items loaded",
      no_channels: "No results matching your query",
      
      fav_title: "Personal Library",
      fav_empty_title: "Your library is empty",
      fav_empty_desc: "Tap the heart or bookmark icon on any channel, movie or show to add it to your personal library.",
      
      settings_title: "Settings & Options",
      settings_account_guest: "Guest (Not logged in)",
      settings_account_user: "Registered User",
      settings_account_guest_sub: "Sign in to sync your library in cloud",
      settings_login_btn: "Sign In",
      settings_logout_btn: "Sign Out",
      
      group_appearance: "Appearance & Language",
      setting_lang: "App Language",
      setting_accent: "Glow Color Accent",
      group_providers: "Playback Sources",
      setting_provider_title: "External playback sources",
      setting_provider_desc: "Some links may be unavailable; each source controls its quality and subtitles.",
      setting_provider_status: "External sources",
      
      group_about: "About & Legal",
      setting_terms: "User Agreement & Terms",
      setting_terms_desc: "Disclaimer and content policies",
      setting_version: "App Version",
      setting_version_status: "Latest V2.0(Alpha)",
      setting_install: "Install App to Screen",
      setting_install_desc: "Run as a native standalone app",
      
      group_storage: "Storage & Cache",
      setting_cache: "Clear App Cache",
      setting_cache_desc: "Reload and refresh channels & movies data",
      cache_cleared: "App cache cleared and refreshed",
      
      terms_modal_title: "Terms of Service & Usage Policy",
      terms_h1: "1. Legal Disclaimer",
      terms_p1: "'Bit Live' is a software application and multimedia tool aggregating publicly available stream links and TMDB metadata. The app does not host media or video files on its servers.",
      terms_h2: "2. Fair Personal Use",
      terms_p2: "The application is intended for personal, non-commercial media access. The user is responsible for compliance with local regulations and viewing choices.",
      terms_h3: "3. Stream Availability & Torrentio",
      terms_p3: "Broadcast quality depends on third-party stream originators, torrent health and local bandwidth. Continuous uptime for external streams is not warranted.",
      terms_h4: "4. Updates & Alpha Build",
      terms_p4: "This release V2.0(Alpha) is continuously enhanced for maximum performance, multi-device agility, and fluid Dark Glass interface aesthetics.",
      btn_close: "Close",
      
      toast_fav_added: "Added to favorites ❤️",
      toast_fav_removed: "Removed from favorites",
      toast_watchlist_added: "Added to watchlist 🔖",
      toast_watchlist_removed: "Removed from watchlist",
      toast_lang_changed: "Language updated successfully",
      toast_installed: "App installed successfully"
    },
    fr: {
      app_name: "Bit",
      app_tagline: "Streaming Live Ultra HD • Films et Séries",
      nav_home: "Accueil",
      nav_channels: "Chaînes",
      nav_movies: "Films",
      nav_series: "Séries",
      nav_favorites: "Bibliothèque",
      nav_settings: "Paramètres",
      
      hero_badge: "Direct & Cinéma Instantané",
      hero_title: "Tout le divertissement à portée de main",
      hero_desc: "Parcourez les chaînes en direct et les informations sur les films et séries. La lecture et la qualité dépendent des sources externes.",
      btn_explore: "Explorer les chaînes",
      btn_movies: "Films & Séries",
      btn_favorites: "Ma bibliothèque",
      btn_watch: "Regarder",
      btn_watchlist: "À voir plus tard",
      
      stat_channels: "Chaînes actives",
      stat_vod: "Cinéma VOD",
      stat_servers: "Sources externes",
      stat_quality: "Qualité selon la source",
      
      section_continue: "Reprendre la lecture",
      section_categories: "Catégories en vedette",
      section_featured: "Chaînes populaires",
      section_trending_movies: "Films du moment",
      section_all_channels: "Guide des chaînes",
      see_all: "Tout voir",
      cat_all: "Tout",
      
      filter_popular: "Populaires",
      filter_top_rated: "Mieux notés",
      filter_trending: "Tendances",
      
      search_placeholder: "Rechercher une chaîne...",
      search_movie_placeholder: "Rechercher un film...",
      search_series_placeholder: "Rechercher une série...",
      channels_count: "chaînes disponibles",
      loading_more: "Chargement...",
      all_loaded: "Tout est chargé",
      no_channels: "Aucun résultat trouvé",
      
      fav_title: "Ma bibliothèque",
      fav_empty_title: "Votre liste est vide",
      fav_empty_desc: "Cliquez sur l'icône de cœur ou de signet pour ajouter à votre bibliothèque.",
      
      settings_title: "Paramètres",
      settings_account_guest: "Invité (non connecté)",
      settings_account_user: "Utilisateur enregistré",
      settings_account_guest_sub: "Connectez-vous pour synchroniser",
      settings_login_btn: "Connexion",
      settings_logout_btn: "Déconnexion",
      
      group_appearance: "Apparence et Langue",
      setting_lang: "Langue de l'application",
      setting_accent: "Couleur d'accentuation",
      group_providers: "Sources de lecture",
      setting_provider_title: "Sources de lecture externes",
      setting_provider_desc: "Certains liens peuvent être indisponibles ; la source contrôle la qualité et les sous-titres.",
      setting_provider_status: "Sources externes",
      
      group_about: "À propos et Mentions légales",
      setting_terms: "Conditions d'utilisation",
      setting_terms_desc: "Politique et mentions légales",
      setting_version: "Version de l'application",
      setting_version_status: "Dernière version V2.0(Alpha)",
      setting_install: "Installer l'application",
      setting_install_desc: "Exécuter comme application native",
      
      group_storage: "Stockage et Cache",
      setting_cache: "Vider le cache",
      setting_cache_desc: "Recharger les chaînes et les films",
      cache_cleared: "Cache vidé avec succès",
      
      terms_modal_title: "Conditions d'utilisation et politique",
      terms_h1: "1. Avertissement légal",
      terms_p1: "'Bit Live' est un lecteur multimédia affichant des flux publics et métadonnées TMDB. L'application n'héberge aucun contenu sur ses serveurs.",
      terms_h2: "2. Utilisation personnelle",
      terms_p2: "Ce service est destiné à un usage personnel et non commercial.",
      terms_h3: "3. Disponibilité des flux",
      terms_p3: "La qualité du flux dépend des sources tierces et de votre connexion Internet.",
      terms_h4: "4. Version Alpha",
      terms_p4: "Cette version V2.0(Alpha) est régulièrement mise à jour.",
      btn_close: "Fermer",
      
      toast_fav_added: "Ajouté aux favoris ❤️",
      toast_fav_removed: "Retiré des favoris",
      toast_watchlist_added: "Ajouté à la liste 🔖",
      toast_watchlist_removed: "Retiré de la liste",
      toast_lang_changed: "Langue mise à jour",
      toast_installed: "Application installée avec succès"
    },
    es: {
      app_name: "Bit",
      app_tagline: "Transmisión en vivo Ultra HD • Películas y Series",
      nav_home: "Inicio",
      nav_channels: "Canales",
      nav_movies: "Películas",
      nav_series: "Series",
      nav_favorites: "Biblioteca",
      nav_settings: "Ajustes",
      
      hero_badge: "En Vivo y Cine Instantáneo",
      hero_title: "El universo del entretenimiento en tus manos",
      hero_desc: "Explora canales en directo e información de películas y series. La reproducción y la calidad dependen de fuentes externas.",
      btn_explore: "Explorar Canales",
      btn_movies: "Películas y Series",
      btn_favorites: "Mi Biblioteca",
      btn_watch: "Ver Ahora",
      btn_watchlist: "Mi Lista",
      
      stat_channels: "Canales Activos",
      stat_vod: "Cine VOD",
      stat_servers: "Fuentes externas",
      stat_quality: "Calidad según la fuente",
      
      section_continue: "Continuar Viendo",
      section_categories: "Categorías Destacadas",
      section_featured: "Canales Principales",
      section_trending_movies: "Películas Populares",
      section_all_channels: "Directorio de Canales",
      see_all: "Ver Todo",
      cat_all: "Todo",
      
      filter_popular: "Populares",
      filter_top_rated: "Mejor Valoradas",
      filter_trending: "Tendencias",
      
      search_placeholder: "Buscar canal...",
      search_movie_placeholder: "Buscar película...",
      search_series_placeholder: "Buscar serie...",
      channels_count: "canales disponibles",
      loading_more: "Cargando más...",
      all_loaded: "Todo cargado",
      no_channels: "No se encontraron resultados",
      
      fav_title: "Mi Biblioteca",
      fav_empty_title: "Tu lista está vacía",
      fav_empty_desc: "Toca el corazón o marcador para guardar en tu biblioteca.",
      
      settings_title: "Ajustes y Opciones",
      settings_account_guest: "Invitado (no registrado)",
      settings_account_user: "Usuario Registrado",
      settings_account_guest_sub: "Inicia sesión para sincronizar",
      settings_login_btn: "Iniciar Sesión",
      settings_logout_btn: "Cerrar Sesión",
      
      group_appearance: "Apariencia e Idioma",
      setting_lang: "Idioma de la Aplicación",
      setting_accent: "Color de Acento",
      group_providers: "Fuentes de reproducción",
      setting_provider_title: "Fuentes externas",
      setting_provider_desc: "Algunos enlaces pueden no estar disponibles; cada fuente controla la calidad y los subtítulos.",
      setting_provider_status: "Fuentes externas",
      
      group_about: "Acerca de y Términos",
      setting_terms: "Condiciones de Uso",
      setting_terms_desc: "Políticas y descargo de responsabilidad",
      setting_version: "Versión de la App",
      setting_version_status: "Última versión V2.0(Alpha)",
      setting_install: "Instalar Aplicación",
      setting_install_desc: "Ejecutar como app nativa",
      
      group_storage: "Almacenamiento y Caché",
      setting_cache: "Borrar Caché",
      setting_cache_desc: "Recargar canales y películas",
      cache_cleared: "Caché borrada exitosamente",
      
      terms_modal_title: "Condiciones de Uso y Política",
      terms_h1: "1. Descargo de Responsabilidad",
      terms_p1: "'Bit Live' es una herramienta multimedia que recopila enlaces y metadatos públicos de TMDB. La aplicación no aloja archivos multimedia en sus servidores.",
      terms_h2: "2. Uso Personal Justo",
      terms_p2: "El servicio es para fines personales y no comerciales.",
      terms_h3: "3. Disponibilidad de Transmisiones",
      terms_p3: "La calidad de reproducción depende de fuentes externas y de su velocidad de conexión.",
      terms_h4: "4. Versión Alpha",
      terms_p4: "Esta versión V2.0(Alpha) se actualiza continuamente.",
      btn_close: "Cerrar",
      
      toast_fav_added: "Añadido a favoritos ❤️",
      toast_fav_removed: "Eliminado de favoritos",
      toast_watchlist_added: "Añadido a mi lista 🔖",
      toast_watchlist_removed: "Eliminado de mi lista",
      toast_lang_changed: "Idioma actualizado",
      toast_installed: "Aplicación instalada con éxito"
    },
    de: {
      app_name: "Bit",
      app_tagline: "Ultra-HD Live-Streaming • Filme & Serien",
      nav_home: "Start",
      nav_channels: "Sender",
      nav_movies: "Filme",
      nav_series: "Serien",
      nav_favorites: "Bibliothek",
      nav_settings: "Einstellungen",
      
      hero_badge: "Live-Streams & Sofort-Kino",
      hero_title: "Die ganze Welt des Streamings",
      hero_desc: "Live-Sender sowie Informationen zu Filmen und Serien entdecken. Wiedergabe und Qualität hängen von externen Quellen ab.",
      btn_explore: "Sender durchsuchen",
      btn_movies: "Filme & Serien",
      btn_favorites: "Meine Bibliothek",
      btn_watch: "Jetzt ansehen",
      btn_watchlist: "Merkliste",
      
      stat_channels: "Aktive Sender",
      stat_vod: "VOD Kino",
      stat_servers: "Externe Quellen",
      stat_quality: "Qualität je nach Quelle",
      
      section_continue: "Weiterschauen",
      section_categories: "Beliebte Kategorien",
      section_featured: "Top Live-Sender",
      section_trending_movies: "Aktuelle Filme",
      section_all_channels: "Senderverzeichnis",
      see_all: "Alle anzeigen",
      cat_all: "Alle",
      
      filter_popular: "Beliebt",
      filter_top_rated: "Bestbewertet",
      filter_trending: "Trends",
      
      search_placeholder: "Sender suchen...",
      search_movie_placeholder: "Film suchen...",
      search_series_placeholder: "Serie suchen...",
      channels_count: "Sender verfügbar",
      loading_more: "Laden...",
      all_loaded: "Alle geladen",
      no_channels: "Keine Treffer gefunden",
      
      fav_title: "Meine Bibliothek",
      fav_empty_title: "Deine Liste ist leer",
      fav_empty_desc: "Tippe auf das Herz- oder Lesezeichensymbol, um Inhalte zu deiner Bibliothek hinzuzufügen.",
      
      settings_title: "Einstellungen",
      settings_account_guest: "Gast (nicht angemeldet)",
      settings_account_user: "Registrierter Benutzer",
      settings_account_guest_sub: "Anmelden zur Cloud-Synchronisierung",
      settings_login_btn: "Anmelden",
      settings_logout_btn: "Abmelden",
      
      group_appearance: "Erscheinungsbild & Sprache",
      setting_lang: "App-Sprache",
      setting_accent: "Akzentfarbe",
      group_providers: "Wiedergabequellen",
      setting_provider_title: "Externe Wiedergabequellen",
      setting_provider_desc: "Einige Links sind möglicherweise nicht verfügbar; Qualität und Untertitel werden von der Quelle bestimmt.",
      setting_provider_status: "Externe Quellen",
      
      group_about: "Über uns & Rechtliches",
      setting_terms: "Nutzungsbedingungen",
      setting_terms_desc: "Haftungsausschluss und Richtlinien",
      setting_version: "App-Version",
      setting_version_status: "Neueste V2.0(Alpha)",
      setting_install: "App installieren",
      setting_install_desc: "Als eigenständige App ausführen",
      
      group_storage: "Speicher & Cache",
      setting_cache: "Cache leeren",
      setting_cache_desc: "Sender- und Filmdaten aktualisieren",
      cache_cleared: "Cache erfolgreich geleert",
      
      terms_modal_title: "Nutzungsbedingungen & Richtlinien",
      terms_h1: "1. Haftungsausschluss",
      terms_p1: "'Bit Live' ist eine Medien-Software zur Darstellung öffentlich verfügbarer Streams und TMDB-Daten. Die App hostet keine Medien auf eigenen Servern.",
      terms_h2: "2. Private Nutzung",
      terms_p2: "Die Nutzung dient ausschließlich privaten, nicht-kommerziellen Zwecken.",
      terms_h3: "3. Verfügbarkeit",
      terms_p3: "Die Stream-Qualität hängt von Drittanbietern und Ihrer Internetverbindung ab.",
      terms_h4: "4. Alpha-Version",
      terms_p4: "Diese Version V2.0(Alpha) wird kontinuierlich verbessert.",
      btn_close: "Schließen",
      
      toast_fav_added: "Zu Favoriten hinzugefügt ❤️",
      toast_fav_removed: "Aus Favoriten entfernt",
      toast_watchlist_added: "Zur Merkliste hinzugefügt 🔖",
      toast_watchlist_removed: "Von Merkliste entfernt",
      toast_lang_changed: "Sprache erfolgreich geändert",
      toast_installed: "App erfolgreich installiert"
    },
    tr: {
      app_name: "Bit",
      app_tagline: "Ultra HD Canlı Yayın • Film ve Diziler",
      nav_home: "Ana Sayfa",
      nav_channels: "Kanallar",
      nav_movies: "Filmler",
      nav_series: "Diziler",
      nav_favorites: "Kütüphane",
      nav_settings: "Ayarlar",
      
      hero_badge: "Canlı Yayın & Anında Sinema",
      hero_title: "Eğlence dünyası parmaklarınızın ucunda",
      hero_desc: "Canlı kanalları ve film ve dizi bilgilerini keşfedin. Oynatma ve kalite harici kaynakların kullanılabilirliğine bağlıdır.",
      btn_explore: "Kanalları Keşfet",
      btn_movies: "Film ve Diziler",
      btn_favorites: "Kütüphanem",
      btn_watch: "Şimdi İzle",
      btn_watchlist: "İzleme Listesi",
      
      stat_channels: "Aktif Kanal",
      stat_vod: "VOD Sinema",
      stat_servers: "Harici kaynaklar",
      stat_quality: "Kaynağa bağlı kalite",
      
      section_continue: "İzlemeye Devam Et",
      section_categories: "Öne Çıkan Kategoriler",
      section_featured: "Popüler Canlı Kanallar",
      section_trending_movies: "Gündemdeki Filmler",
      section_all_channels: "Kanal Rehberi",
      see_all: "Tümünü Gör",
      cat_all: "Tümü",
      
      filter_popular: "Popüler",
      filter_top_rated: "En Çok Beğenilenler",
      filter_trending: "Haftanın Trendleri",
      
      search_placeholder: "Kanal ara...",
      search_movie_placeholder: "Film ara...",
      search_series_placeholder: "Dizi ara...",
      channels_count: "kanal mevcut",
      loading_more: "Yükleniyor...",
      all_loaded: "Tümü yüklendi",
      no_channels: "Aramanıza uygun sonuç bulunamadı",
      
      fav_title: "Kişisel Kütüphanem",
      fav_empty_title: "Listeniz şu anda boş",
      fav_empty_desc: "Kütüphanenize eklemek için herhangi bir kanal veya filmin kalp simgesine dokunun.",
      
      settings_title: "Ayarlar ve Seçenekler",
      settings_account_guest: "Misafir (Giriş yapılmadı)",
      settings_account_user: "Kayıtlı Kullanıcı",
      settings_account_guest_sub: "Verilerinizi buluta kaydetmek için giriş yapın",
      settings_login_btn: "Giriş Yap",
      settings_logout_btn: "Çıkış Yap",
      
      group_appearance: "Görünüm ve Dil",
      setting_lang: "Uygulama Dili",
      setting_accent: "Vurgu Rengi",
      group_providers: "Oynatma Kaynakları",
      setting_provider_title: "Harici oynatma kaynakları",
      setting_provider_desc: "Bazı bağlantılar kullanılamayabilir; kalite ve altyazılar kaynağa bağlıdır.",
      setting_provider_status: "Harici kaynaklar",
      
      group_about: "Hakkında ve Şartlar",
      setting_terms: "Kullanım Koşulları ve Gizlilik",
      setting_terms_desc: "Yasal uyarı ve şartlar",
      setting_version: "Uygulama Sürümü",
      setting_version_status: "En Son Sürüm V2.0(Alpha)",
      setting_install: "Uygulamayı Yükle",
      setting_install_desc: "Yerel bir uygulama olarak çalıştırın",
      
      group_storage: "Depolama ve Önbellek",
      setting_cache: "Önbelleği Temizle",
      setting_cache_desc: "Kanal ve film verilerini yenileyin",
      cache_cleared: "Önbellek temizlendi ve güncellendi",
      
      terms_modal_title: "Kullanım Koşulları ve Politikası",
      terms_h1: "1. Yasal Uyarı",
      terms_p1: "'Bit Live', kamuya açık yayın bağlantılarını ve TMDB verilerini sunan bir multimedya aracıdır. Uygulama kendi sunucularında video barındırmaz.",
      terms_h2: "2. Adil Kişisel Kullanım",
      terms_p2: "Hizmet kişisel ve ticari olmayan amaçlar içindir.",
      terms_h3: "3. Yayın Kararlılığı",
      terms_p3: "Yayın kalitesi harici kaynaklara ve internet bağlantınıza bağlıdır.",
      terms_h4: "4. Alpha Sürüm",
      terms_p4: "Bu V2.0(Alpha) sürümü sürekli olarak güncellenmektedir.",
      btn_close: "Kapat",
      
      toast_fav_added: "Favorilere eklendi ❤️",
      toast_fav_removed: "Favorilerden çıkarıldı",
      toast_watchlist_added: "İzleme listesine eklendi 🔖",
      toast_watchlist_removed: "İzleme listesinden çıkarıldı",
      toast_lang_changed: "Dil başarıyla değiştirildi",
      toast_installed: "Uygulama başarıyla yüklendi"
    }
  };

  // Multi-language category mapping
  var CAT_I18N = {
    ar: { sports: 'رياضة', news: 'أخبار', movies: 'أفلام', series: 'مسلسلات', kids: 'أطفال', documentary: 'وثائقيات', religious: 'دينية', educational: 'تعليمية', entertainment: 'ترفيه', general: 'عامة' },
    en: { sports: 'Sports', news: 'News', movies: 'Movies', series: 'Series', kids: 'Kids', documentary: 'Documentaries', religious: 'Religious', educational: 'Educational', entertainment: 'Entertainment', general: 'General' },
    fr: { sports: 'Sports', news: 'Actualités', movies: 'Films', series: 'Séries', kids: 'Enfants', documentary: 'Documentaires', religious: 'Religieux', educational: 'Éducatif', entertainment: 'Divertissement', general: 'Général' },
    es: { sports: 'Deportes', news: 'Noticias', movies: 'Películas', series: 'Series', kids: 'Infantil', documentary: 'Documentales', religious: 'Religioso', educational: 'Educativo', entertainment: 'Entretenimiento', general: 'General' },
    de: { sports: 'Sport', news: 'Nachrichten', movies: 'Filme', series: 'Serien', kids: 'Kinder', documentary: 'Dokumentationen', religious: 'Religiös', educational: 'Bildung', entertainment: 'Unterhaltung', general: 'Allgemein' },
    tr: { sports: 'Spor', news: 'Haberler', movies: 'Filmler', series: 'Diziler', kids: 'Çocuk', documentary: 'Belgesel', religious: 'Dini', educational: 'Eğitici', entertainment: 'Eğlence', general: 'Genel' }
  };

  // -------------------------------------------------------------
  // DOM ELEMENTS
  // -------------------------------------------------------------
  var splashEl = document.getElementById('appSplash');
  var bottomNav = document.getElementById('floatingBottomNav');
  var views = document.querySelectorAll('.app-view');
  var toastEl = document.getElementById('appToast');
  
  // Home View elements
  var homeFeaturedGrid = document.getElementById('homeFeaturedGrid');
  var homeTrendingMoviesGrid = document.getElementById('homeTrendingMoviesGrid');
  var homeCategoriesRow = document.getElementById('homeCategoriesRow');
  var continueWatchingWrap = document.getElementById('continueWatchingWrap');
  var continueWatchingSlider = document.getElementById('continueWatchingSlider');
  var totalCountEl = document.getElementById('totalCount');
  
  // Channels View elements
  var channelsGrid = document.getElementById('channelsGrid');
  var categoryTabs = document.getElementById('categoryTabs');
  var searchInput = document.getElementById('searchInput');
  var searchClearBtn = document.getElementById('searchClearBtn');
  var resultCountEl = document.getElementById('resultCount');
  var loadingIndicator = document.getElementById('loadingIndicator');
  var endMessage = document.getElementById('endMessage');
  var emptyState = document.getElementById('emptyState');
  var loadMoreSentinel = document.getElementById('loadMoreSentinel');
  var channelFilterBtn = document.getElementById('channelFilterBtn');
  var channelFilterLabel = document.getElementById('channelFilterLabel');
  var channelFilterMenu = document.getElementById('channelFilterMenu');
  
  // Movies View elements
  var moviesGrid = document.getElementById('moviesGrid');
  var movieCategoryTabs = document.getElementById('movieCategoryTabs');
  var movieGenresRow = document.getElementById('movieGenresRow');
  var movieSearchInput = document.getElementById('movieSearchInput');
  var movieFilterBtn = document.getElementById('movieFilterBtn');
  var movieFilterLabel = document.getElementById('movieFilterLabel');
  var movieFilterMenu = document.getElementById('movieFilterMenu');
  var loadMoreMoviesSentinel = document.getElementById('loadMoreMoviesSentinel');

  // Series View elements
  var seriesGrid = document.getElementById('seriesGrid');
  var seriesCategoryTabs = document.getElementById('seriesCategoryTabs');
  var seriesGenresRow = document.getElementById('seriesGenresRow');
  var seriesSearchInput = document.getElementById('seriesSearchInput');
  var seriesFilterBtn = document.getElementById('seriesFilterBtn');
  var seriesFilterLabel = document.getElementById('seriesFilterLabel');
  var seriesFilterMenu = document.getElementById('seriesFilterMenu');
  var loadMoreSeriesSentinel = document.getElementById('loadMoreSeriesSentinel');

  // Favorites & Watchlist View
  var favoritesGrid = document.getElementById('favoritesGrid');
  var watchlistGrid = document.getElementById('watchlistGrid');
  var favoritesEmpty = document.getElementById('favoritesEmpty');
  var favSubTabs = document.getElementById('favSubTabs');
  
  // VOD Details Modal
  var vodDetailsModal = document.getElementById('vodDetailsModal');
  var closeVodModalBtn = document.getElementById('closeVodModalBtn');
  var vodSheetHero = document.getElementById('vodSheetHero');
  var vodModalTitle = document.getElementById('vodModalTitle');
  var vodModalYear = document.getElementById('vodModalYear');
  var vodModalRating = document.getElementById('vodModalRating');
  var vodModalGenres = document.getElementById('vodModalGenres');
  var vodModalOverview = document.getElementById('vodModalOverview');
  var vodModalPlayBtn = document.getElementById('vodModalPlayBtn');
  var vodModalWatchlistBtn = document.getElementById('vodModalWatchlistBtn');
  var vodSeasonsContainer = document.getElementById('vodSeasonsContainer');
  var vodSeasonTabs = document.getElementById('vodSeasonTabs');
  var vodSeasonSelect = document.getElementById('vodSeasonSelect');
  var vodEpisodesList = document.getElementById('vodEpisodesList');

  // Settings & Modals
  var termsModal = document.getElementById('termsModal');
  var closeTermsModal = document.getElementById('closeTermsModal');
  var openTermsBtn = document.getElementById('openTermsBtn');
  var clearCacheBtn = document.getElementById('clearCacheBtn');
  var installAppRow = document.getElementById('installAppRow');

  // -------------------------------------------------------------
  // HELPER FUNCTIONS
  // -------------------------------------------------------------
  function t(key) {
    var lang = state.lang;
    return (I18N[lang] && I18N[lang][key]) || (I18N['ar'][key]) || key;
  }

  var VOD_TEXT = {
    ar: { movie: 'فيلم', series: 'مسلسل', noOverview: 'لا يوجد وصف متاح لهذا العمل حالياً.', watchlist: 'قائمة المشاهدة', inWatchlist: 'في قائمتي', loadingEpisodes: 'جاري تحميل الحلقات...', noEpisodes: 'لا توجد حلقات متاحة لهذا الموسم.', episode: 'الحلقة', minute: 'د', continueMovie: 'متابعة فيلم', continueEpisode: 'مسلسل • الموسم {season} الحلقة {episode}', completed: 'مكتمل {pct}٪' },
    en: { movie: 'Movie', series: 'Series', noOverview: 'No description is available for this title.', watchlist: 'Watchlist', inWatchlist: 'In my list', loadingEpisodes: 'Loading episodes...', noEpisodes: 'No episodes are available for this season.', episode: 'Episode', minute: 'min', continueMovie: 'Continue movie', continueEpisode: 'Series • Season {season}, episode {episode}', completed: '{pct}% watched' },
    fr: { movie: 'Film', series: 'Série', noOverview: 'Aucun résumé disponible pour ce titre.', watchlist: 'Ma liste', inWatchlist: 'Dans ma liste', loadingEpisodes: 'Chargement des épisodes…', noEpisodes: 'Aucun épisode disponible pour cette saison.', episode: 'Épisode', minute: 'min', continueMovie: 'Reprendre le film', continueEpisode: 'Série • Saison {season}, épisode {episode}', completed: '{pct} % regardé' },
    es: { movie: 'Película', series: 'Serie', noOverview: 'No hay descripción disponible para este título.', watchlist: 'Mi lista', inWatchlist: 'En mi lista', loadingEpisodes: 'Cargando episodios…', noEpisodes: 'No hay episodios disponibles para esta temporada.', episode: 'Episodio', minute: 'min', continueMovie: 'Continuar película', continueEpisode: 'Serie • Temporada {season}, episodio {episode}', completed: '{pct}% visto' },
    de: { movie: 'Film', series: 'Serie', noOverview: 'Für diesen Titel ist keine Beschreibung verfügbar.', watchlist: 'Merkliste', inWatchlist: 'Auf meiner Liste', loadingEpisodes: 'Folgen werden geladen…', noEpisodes: 'Für diese Staffel sind keine Folgen verfügbar.', episode: 'Folge', minute: 'Min.', continueMovie: 'Film fortsetzen', continueEpisode: 'Serie • Staffel {season}, Folge {episode}', completed: '{pct}% gesehen' },
    tr: { movie: 'Film', series: 'Dizi', noOverview: 'Bu yapım için açıklama yok.', watchlist: 'İzleme listesi', inWatchlist: 'Listemde', loadingEpisodes: 'Bölümler yükleniyor…', noEpisodes: 'Bu sezon için bölüm yok.', episode: 'Bölüm', minute: 'dk', continueMovie: 'Filme devam et', continueEpisode: 'Dizi • Sezon {season}, bölüm {episode}', completed: '%{pct} izlendi' }
  };

  function vodText(key) {
    return (VOD_TEXT[state.lang] && VOD_TEXT[state.lang][key]) || VOD_TEXT.en[key] || key;
  }

  function showToast(msg) {
    if (!toastEl) return;
    toastEl.querySelector('.toast-text').textContent = msg;
    toastEl.classList.add('show');
    clearTimeout(toastEl._timer);
    toastEl._timer = setTimeout(function () {
      toastEl.classList.remove('show');
    }, 2800);
  }

  function api(params, cb) {
    var q = [];
    for (var k in params) {
      if (params.hasOwnProperty(k)) {
        q.push(encodeURIComponent(k) + '=' + encodeURIComponent(params[k]));
      }
    }
    var xhr = new XMLHttpRequest();
    xhr.open('GET', 'api.php?' + q.join('&'), true);
    xhr.onload = function () {
      try {
        var res = JSON.parse(xhr.responseText);
        if (params.lang && params.lang !== state.lang) {
          cb(null);
          return;
        }
        cb(res.success ? res.data : null);
      } catch (err) {
        cb(null);
      }
    };
    xhr.onerror = function () { cb(null); };
    xhr.send();
  }

  function escapeHtml(str) {
    if (!str) return '';
    var div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
  }

  // -------------------------------------------------------------
  // LANGUAGE & LOCALIZATION SWITCHER
  // -------------------------------------------------------------
  function applyLanguage(lang) {
    if (!I18N[lang]) lang = 'ar';
    state.lang = lang;
    localStorage.setItem('bitlive_lang', lang);
    document.documentElement.lang = lang;
    document.documentElement.dir = (lang === 'ar' ? 'rtl' : 'ltr');

    var langSelect = document.getElementById('appLangSelect');
    if (langSelect) langSelect.value = lang;

    document.querySelectorAll('[data-i18n]').forEach(function (el) {
      var key = el.getAttribute('data-i18n');
      el.textContent = t(key);
    });

    document.querySelectorAll('[data-i18n-placeholder]').forEach(function (el) {
      var key = el.getAttribute('data-i18n-placeholder');
      el.setAttribute('placeholder', t(key));
    });

    document.querySelectorAll('.lang-btn').forEach(function (btn) {
      if (btn.getAttribute('data-lang') === lang) {
        btn.classList.add('active');
      } else {
        btn.classList.remove('active');
      }
    });

    renderCategoryPills(state.categories);

    // Re-render live channels with localized category labels
    loadChannels(false);

    // Reload TMDB movies and series in the newly selected language
    loadMovies(false);
    loadSeries(false);
    if (movieGenresRow) loadGenres('movie', movieGenresRow);
    if (seriesGenresRow) loadGenres('tv', seriesGenresRow);
  }

  // -------------------------------------------------------------
  // ACCENT COLOR PICKER
  // -------------------------------------------------------------
  function applyAccent(accent) {
    state.accent = accent;
    localStorage.setItem('bitlive_accent', accent);
    document.body.setAttribute('data-accent', accent);

    document.querySelectorAll('.accent-dot').forEach(function (dot) {
      if (dot.getAttribute('data-accent-name') === accent) {
        dot.classList.add('active');
      } else {
        dot.classList.remove('active');
      }
    });
  }

  // -------------------------------------------------------------
  // TAB NAVIGATION (FLOATING BOTTOM BAR)
  // -------------------------------------------------------------
  function switchTab(tabId) {
    state.activeTab = tabId;

    views.forEach(function (v) {
      if (v.id === 'view-' + tabId) {
        v.classList.add('active');
      } else {
        v.classList.remove('active');
      }
    });

    if (bottomNav) {
      bottomNav.querySelectorAll('.nav-item-btn').forEach(function (btn) {
        if (btn.getAttribute('data-tab') === tabId) {
          btn.classList.add('active');
        } else {
          btn.classList.remove('active');
        }
      });
    }

    window.scrollTo({ top: 0, behavior: 'smooth' });

    // Custom tab activations
    if (tabId === 'movies' && state.movies.length === 0) {
      loadMovies(false);
      loadGenres('movie', movieGenresRow);
    } else if (tabId === 'series' && state.series.length === 0) {
      loadSeries(false);
      loadGenres('tv', seriesGenresRow);
    } else if (tabId === 'favorites') {
      loadLibrary();
    } else if (tabId === 'home') {
      loadContinueWatching();
    }
  }

  // -------------------------------------------------------------
  // CONTINUE WATCHING (متابعة المشاهدة وحفظ التقدم)
  // -------------------------------------------------------------
  function renderContinueWatchingCards(items) {
    if (!continueWatchingWrap || !continueWatchingSlider) return;
    if (!items || items.length === 0) {
      continueWatchingWrap.style.display = 'none';
      return;
    }

    continueWatchingWrap.style.display = 'block';
    continueWatchingSlider.innerHTML = '';

    items.slice(0, 12).forEach(function (it) {
      var duration = Number(it.duration) || 1;
      var curTime = Number(it.current_time) || 0;
      var pct = Math.min(100, Math.max(0, Math.round((curTime / duration) * 100)));
      var card = document.createElement('a');
      card.className = 'continue-watch-card';
      var playUrl = 'player.php?type=' + encodeURIComponent(it.media_type) + '&id=' + it.tmdb_id + '&season=' + (it.season || 1) + '&episode=' + (it.episode || 1) + '&lang=' + encodeURIComponent(state.lang);
      card.href = playUrl;

      var titleText = it.title || (it.media_type === 'movie' ? vodText('continueMovie') : vodText('continueEpisode'));
      var subText = it.media_type === 'movie' ? 'فيلم سينمائي' : ('الموسم ' + (it.season || 1) + ' • الحلقة ' + (it.episode || 1));
      if (it.episode_title) {
        subText += ' (' + it.episode_title + ')';
      }
      var completedText = pct + '% مكتمل';

      var thumbHtml = it.poster 
        ? '<img src="' + escapeHtml(it.poster) + '" alt="' + escapeHtml(titleText) + '" loading="lazy">'
        : '<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;background:#0d111b;color:var(--text-muted);font-size:1.8rem;"><i class="fas fa-film"></i></div>';

      card.innerHTML = 
        '<div class="continue-media-box">' +
          thumbHtml +
          '<div class="continue-play-overlay"><div class="continue-play-badge"><i class="fas fa-play"></i></div></div>' +
          '<div class="continue-progress-bar"><div class="continue-progress-fill" style="width:' + pct + '%;"></div></div>' +
        '</div>' +
        '<div class="continue-details-box">' +
          '<h4 title="' + escapeHtml(titleText) + '">' + escapeHtml(titleText) + '</h4>' +
          '<span style="color:var(--text-muted);font-size:0.75rem;">' + escapeHtml(subText) + '</span>' +
          '<span style="color:var(--accent);font-weight:700;font-size:0.75rem;margin-top:2px;">' + escapeHtml(completedText) + '</span>' +
        '</div>';

      continueWatchingSlider.appendChild(card);
    });
  }

  function loadContinueWatching() {
    if (!continueWatchingWrap || !continueWatchingSlider) return;

    if (typeof APP_USER !== 'undefined' && APP_USER) {
      api({ action: 'continue_watching' }, function (data) {
        if (Array.isArray(data) && data.length > 0) {
          renderContinueWatchingCards(data);
          return;
        }
        loadLocalContinueWatching();
      });
    } else {
      loadLocalContinueWatching();
    }
  }

  function loadLocalContinueWatching() {
    var items = [];
    try {
      var localProg = JSON.parse(localStorage.getItem('bitlive_progress') || '{}');
      for (var k in localProg) {
        var p = localProg[k];
        var parts = k.split('_');
        if (parts.length >= 4 && p.duration > 0 && (p.current_time / p.duration) < 0.95 && p.current_time > 5) {
          items.push({
            media_type: parts[0],
            tmdb_id: parts[1],
            season: parts[2],
            episode: parts[3],
            title: p.title || '',
            poster: p.poster || '',
            current_time: p.current_time,
            duration: p.duration,
            updated_at: p.updated_at || 0
          });
        }
      }
    } catch (e) {}
    items.sort(function (a, b) { return b.updated_at - a.updated_at; });
    renderContinueWatchingCards(items);
  }

  // -------------------------------------------------------------
  // MOVIES ENGINE (TMDB)
  // -------------------------------------------------------------
  function loadMovies(append) {
    if (state.movieLoading) return;
    if (!append) {
      state.moviePage = 1;
      state.movieHasMore = true;
      if (moviesGrid) moviesGrid.innerHTML = '';
    }
    if (!state.movieHasMore && append) return;

    state.movieLoading = true;
    var requestLanguage = state.lang;

    api({
      action: 'movies',
      category: state.movieCategory,
      genre: state.movieGenre || '',
      page: state.moviePage,
      lang: requestLanguage
    }, function (data) {
      state.movieLoading = false;
      if (!data || !data.items) {
        if (requestLanguage !== state.lang) loadMovies(false);
        return;
      }

      state.movieHasMore = state.moviePage < data.total_pages;
      state.moviePage++;

      var fragment = document.createDocumentFragment();
      data.items.forEach(function (m) {
        fragment.appendChild(createVODPosterCard(m));
      });

      if (moviesGrid) moviesGrid.appendChild(fragment);

      // Populate Home Trending Movies on initial load
      if (!append && homeTrendingMoviesGrid && state.movieCategory === 'popular' && !state.movieGenre) {
        homeTrendingMoviesGrid.innerHTML = '';
        var slice = data.items.slice(0, 8);
        slice.forEach(function (m) {
          homeTrendingMoviesGrid.appendChild(createVODPosterCard(m));
        });
      }
    });
  }

  // -------------------------------------------------------------
  // SERIES ENGINE (TMDB)
  // -------------------------------------------------------------
  function loadSeries(append) {
    if (state.seriesLoading) return;
    if (!append) {
      state.seriesPage = 1;
      state.seriesHasMore = true;
      if (seriesGrid) seriesGrid.innerHTML = '';
    }
    if (!state.seriesHasMore && append) return;

    state.seriesLoading = true;
    var requestLanguage = state.lang;

    api({
      action: 'series',
      category: state.seriesCategory,
      genre: state.seriesGenre || '',
      page: state.seriesPage,
      lang: requestLanguage
    }, function (data) {
      state.seriesLoading = false;
      if (!data || !data.items) {
        if (requestLanguage !== state.lang) loadSeries(false);
        return;
      }

      state.seriesHasMore = state.seriesPage < data.total_pages;
      state.seriesPage++;

      var fragment = document.createDocumentFragment();
      data.items.forEach(function (s) {
        fragment.appendChild(createVODPosterCard(s));
      });

      if (seriesGrid) seriesGrid.appendChild(fragment);
    });
  }

  // -------------------------------------------------------------
  // VOD POSTER CARD CREATOR (2:3 RATIO)
  // -------------------------------------------------------------
  function createVODPosterCard(item) {
    var card = document.createElement('div');
    card.className = 'vod-poster-card';

    var posterUrl = item.poster || 'assets/images/logo.png';

    card.innerHTML = 
      '<div class="vod-poster-box">' +
        '<img src="' + posterUrl + '" alt="' + escapeHtml(item.title) + '" loading="lazy">' +
        (item.rating ? '<span class="vod-rating-badge"><i class="fas fa-star"></i> ' + item.rating + '</span>' : '') +
        (item.year ? '<span class="vod-year-badge">' + item.year + '</span>' : '') +
      '</div>' +
      '<div class="vod-details-box">' +
        '<h3 class="vod-title-text">' + escapeHtml(item.title) + '</h3>' +
        '<div class="vod-meta-sub">' +
        '<span>' + escapeHtml(vodText(item.type === 'movie' ? 'movie' : 'series')) + '</span>' +
          '<i class="fas fa-play" style="color:var(--accent); font-size:0.75rem;"></i>' +
        '</div>' +
      '</div>';

    card.addEventListener('click', function () {
      openVODDetailsModal(item);
    });

    return card;
  }

  // -------------------------------------------------------------
  // VOD DETAILS MODAL SHEET
  // -------------------------------------------------------------
  var activeVodItem = null;
  function openVODDetailsModal(item) {
    if (!vodDetailsModal) return;
    activeVodItem = item;

    vodSheetHero.style.backgroundImage = item.backdrop ? ('url(' + item.backdrop + ')') : ('url(' + (item.poster || '') + ')');
    vodModalTitle.textContent = item.title;
    vodModalYear.textContent = (item.year || '') + (item.type === 'movie' ? ' • ' + vodText('movie') : ' • ' + vodText('series'));
    vodModalRating.innerHTML = '<i class="fas fa-star"></i> ' + (item.rating || 'N/A');
    vodModalOverview.textContent = item.overview || vodText('noOverview');

    // Watch button
    vodModalPlayBtn.href = 'player.php?type=' + item.type + '&id=' + item.id + (item.type === 'series' ? '&season=1&episode=1' : '') + '&lang=' + encodeURIComponent(state.lang);

    // Check watchlist status
    var inWatchlist = state.guestWatchlist.some(function (w) { return w.id == item.id; });
    vodModalWatchlistBtn.innerHTML = inWatchlist ? '<i class="fas fa-bookmark" style="color:var(--accent);"></i> ' + escapeHtml(vodText('inWatchlist')) : '<i class="far fa-bookmark"></i> ' + escapeHtml(vodText('watchlist'));

    vodModalGenres.innerHTML = '';
    vodSeasonsContainer.style.display = 'none';

    vodDetailsModal.classList.add('active');

    // Fetch full details (for genres, seasons, episodes)
    var action = item.type === 'movie' ? 'movie_details' : 'series_details';
    var requestLanguage = state.lang;
    api({ action: action, id: item.id, lang: requestLanguage }, function (details) {
      if (requestLanguage !== state.lang) {
        openVODDetailsModal(item);
        return;
      }
      if (!details) return;

      if (details.overview) vodModalOverview.textContent = details.overview;
      if (details.backdrop) vodSheetHero.style.backgroundImage = 'url(' + details.backdrop + ')';

      // Genres
      if (details.genres && details.genres.length > 0) {
        vodModalGenres.innerHTML = '';
        details.genres.forEach(function (g) {
          var tag = document.createElement('span');
          tag.className = 'vod-genre-tag';
          tag.textContent = g.name;
          vodModalGenres.appendChild(tag);
        });
      }

      // If Series: setup seasons & episodes
      if (item.type === 'series' && details.seasons && details.seasons.length > 0) {
        vodSeasonsContainer.style.display = 'block';
        if (vodSeasonTabs) {
          vodSeasonTabs.innerHTML = '';
          var validSeasons = details.seasons.filter(function (s) {
            return s.season_number > 0 || (s.episode_count && s.episode_count > 0);
          });
          if (validSeasons.length === 0) validSeasons = details.seasons;

          validSeasons.forEach(function (s, idx) {
            var btn = document.createElement('button');
            btn.className = 'season-tab-pill' + (idx === 0 ? ' active' : '');
            var sLabel = (state.lang === 'ar') ? ('الموسم ' + s.season_number) : 
                         (state.lang === 'fr' ? ('Saison ' + s.season_number) : 
                         (state.lang === 'es' ? ('Temporada ' + s.season_number) : 
                         (state.lang === 'de' ? ('Staffel ' + s.season_number) : 
                         (state.lang === 'tr' ? ('Sezon ' + s.season_number) : ('Season ' + s.season_number)))));
            if (s.name && s.name.indexOf(String(s.season_number)) !== -1) {
              sLabel = s.name;
            }
            var epCountText = s.episode_count ? (' (' + s.episode_count + ')') : '';
            btn.innerHTML = '<i class="fas fa-layer-group" style="font-size:0.75rem;margin-inline-end:4px;opacity:0.7;"></i> ' + escapeHtml(sLabel + epCountText);

            btn.addEventListener('click', function () {
              vodSeasonTabs.querySelectorAll('.season-tab-pill').forEach(function (b) { b.classList.remove('active'); });
              btn.classList.add('active');
              loadSeasonEpisodes(item.id, s.season_number);
            });
            vodSeasonTabs.appendChild(btn);
          });

          loadSeasonEpisodes(item.id, validSeasons[0].season_number);
        }
      }
    });
  }

  function loadSeasonEpisodes(seriesId, seasonNum) {
    if (!vodEpisodesList) return;
    vodEpisodesList.innerHTML = '<div style="text-align:center; padding:25px; color:#94a3b8;"><i class="fas fa-spinner fa-spin"></i> ' + escapeHtml(vodText('loadingEpisodes')) + '</div>';
    var requestLanguage = state.lang;

    api({ action: 'season_episodes', series_id: seriesId, season: seasonNum, lang: requestLanguage }, function (episodes) {
      if (requestLanguage !== state.lang) {
        loadSeasonEpisodes(seriesId, seasonNum);
        return;
      }
      if (!episodes || episodes.length === 0) {
        vodEpisodesList.innerHTML = '<div style="text-align:center; padding:25px; color:#94a3b8;">' + escapeHtml(vodText('noEpisodes')) + '</div>';
        return;
      }
      vodEpisodesList.innerHTML = '';

      var epPrefix = vodText('episode');
      var minSuffix = vodText('minute');

      episodes.forEach(function (ep) {
        var card = document.createElement('a');
        card.className = 'modern-episode-card';
        card.href = 'player.php?type=series&id=' + seriesId + '&season=' + seasonNum + '&episode=' + ep.episode_number + '&lang=' + encodeURIComponent(state.lang);

        var thumbHtml = ep.still 
          ? '<img src="' + ep.still + '" alt="' + escapeHtml(ep.name) + '" loading="lazy" onerror="this.src=\'assets/images/logo.png\';this.style.objectFit=\'contain\';this.style.padding=\'10px\';">'
          : '<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;background:#151926;color:#64748b;"><i class="fas fa-film" style="font-size:1.4rem;"></i></div>';

        var epNumStr = ep.episode_number < 10 ? ('E0' + ep.episode_number) : ('E' + ep.episode_number);
        var durationHtml = ep.runtime ? '<span class="ep-duration-badge"><i class="far fa-clock"></i> ' + ep.runtime + ' ' + minSuffix + '</span>' : '';
        var epTitle = escapeHtml(ep.name ? (epPrefix + ' ' + ep.episode_number + ': ' + ep.name) : (epPrefix + ' ' + ep.episode_number));
        var overviewText = escapeHtml(ep.overview || vodText('noOverview'));

        card.innerHTML = 
          '<div class="ep-thumbnail-box">' +
            thumbHtml +
            '<div class="ep-overlay-play">' +
              '<div class="ep-play-circle"><i class="fas fa-play"></i></div>' +
            '</div>' +
            '<div class="ep-num-badge">' + epNumStr + '</div>' +
          '</div>' +
          '<div class="ep-content-box">' +
            '<div class="ep-header-line">' +
              '<h4 class="ep-title">' + epTitle + '</h4>' +
              durationHtml +
            '</div>' +
            '<p class="ep-overview">' + overviewText + '</p>' +
          '</div>';

        vodEpisodesList.appendChild(card);
      });
    });
  }

  if (closeVodModalBtn && vodDetailsModal) {
    closeVodModalBtn.addEventListener('click', function () {
      vodDetailsModal.classList.remove('active');
    });
    vodDetailsModal.addEventListener('click', function (e) {
      if (e.target === vodDetailsModal) {
        vodDetailsModal.classList.remove('active');
      }
    });
  }

  if (vodModalWatchlistBtn) {
    vodModalWatchlistBtn.addEventListener('click', function () {
      if (!activeVodItem) return;
      var idx = state.guestWatchlist.findIndex(function (w) { return w.id == activeVodItem.id; });
      if (idx >= 0) {
        state.guestWatchlist.splice(idx, 1);
          vodModalWatchlistBtn.innerHTML = '<i class="far fa-bookmark"></i> ' + escapeHtml(vodText('watchlist'));
        showToast(t('toast_watchlist_removed'));
      } else {
        state.guestWatchlist.push(activeVodItem);
          vodModalWatchlistBtn.innerHTML = '<i class="fas fa-bookmark" style="color:var(--accent);"></i> ' + escapeHtml(vodText('inWatchlist'));
        showToast(t('toast_watchlist_added'));
      }
      localStorage.setItem('bitlive_guest_watchlist', JSON.stringify(state.guestWatchlist));
    });
  }

  // -------------------------------------------------------------
  // GENRES LOADER
  // -------------------------------------------------------------
  function loadGenres(type, container) {
    if (!container) return;
    var requestLanguage = state.lang;
    var requestVersion = (container._genreRequestVersion || 0) + 1;
    container._genreRequestVersion = requestVersion;
    container.innerHTML = '';
    api({ action: 'genres', type: type, lang: requestLanguage }, function (genres) {
      if (requestVersion !== container._genreRequestVersion || requestLanguage !== state.lang) return;
      container.innerHTML = '';

      var allBtn = document.createElement('button');
      allBtn.className = 'cat-pill active';
      allBtn.innerHTML = '<i class="fas fa-layer-group"></i> <span>' + escapeHtml(t('cat_all')) + '</span>';
      allBtn.addEventListener('click', function () {
        container.querySelectorAll('.cat-pill').forEach(function (el) { el.classList.remove('active'); });
        allBtn.classList.add('active');
        if (type === 'movie') { state.movieGenre = null; loadMovies(false); }
        else { state.seriesGenre = null; loadSeries(false); }
      });
      container.appendChild(allBtn);

      (Array.isArray(genres) ? genres : []).forEach(function (g) {
        var btn = document.createElement('button');
        btn.className = 'cat-pill';
        btn.textContent = g.name;
        btn.addEventListener('click', function () {
          container.querySelectorAll('.cat-pill').forEach(function (el) { el.classList.remove('active'); });
          btn.classList.add('active');
          if (type === 'movie') { state.movieGenre = g.id; loadMovies(false); }
          else { state.seriesGenre = g.id; loadSeries(false); }
        });
        container.appendChild(btn);
      });
    });
  }

  // -------------------------------------------------------------
  // MOVIES & SERIES CATEGORY TABS
  // -------------------------------------------------------------
  if (movieCategoryTabs) {
    movieCategoryTabs.addEventListener('click', function (e) {
      var pill = e.target.closest('.cat-pill');
      if (!pill) return;
      movieCategoryTabs.querySelectorAll('.cat-pill').forEach(function (el) { el.classList.remove('active'); });
      pill.classList.add('active');
      state.movieCategory = pill.dataset.sub;
      loadMovies(false);
    });
  }

  if (seriesCategoryTabs) {
    seriesCategoryTabs.addEventListener('click', function (e) {
      var pill = e.target.closest('.cat-pill');
      if (!pill) return;
      seriesCategoryTabs.querySelectorAll('.cat-pill').forEach(function (el) { el.classList.remove('active'); });
      pill.classList.add('active');
      state.seriesCategory = pill.dataset.sub;
      loadSeries(false);
    });
  }

  // -------------------------------------------------------------
  // VOD SEARCH
  // -------------------------------------------------------------
  var movieSearchTimeout;
  if (movieSearchInput) {
    movieSearchInput.addEventListener('input', function () {
      clearTimeout(movieSearchTimeout);
      var query = movieSearchInput.value.trim();
      movieSearchTimeout = setTimeout(function () {
        if (!query) { loadMovies(false); return; }
        api({ action: 'search_vod', query: query, type: 'movie', lang: state.lang }, function (results) {
          if (!moviesGrid) return;
          moviesGrid.innerHTML = '';
          if (results && results.length > 0) {
            results.forEach(function (m) { moviesGrid.appendChild(createVODPosterCard(m)); });
          } else {
            moviesGrid.innerHTML = '<div class="glass-empty-box" style="grid-column:1/-1;"><p>لا توجد نتائج مطابقة</p></div>';
          }
        });
      }, 350);
    });
  }

  var seriesSearchTimeout;
  if (seriesSearchInput) {
    seriesSearchInput.addEventListener('input', function () {
      clearTimeout(seriesSearchTimeout);
      var query = seriesSearchInput.value.trim();
      seriesSearchTimeout = setTimeout(function () {
        if (!query) { loadSeries(false); return; }
        api({ action: 'search_vod', query: query, type: 'series', lang: state.lang }, function (results) {
          if (!seriesGrid) return;
          seriesGrid.innerHTML = '';
          if (results && results.length > 0) {
            results.forEach(function (s) { seriesGrid.appendChild(createVODPosterCard(s)); });
          } else {
            seriesGrid.innerHTML = '<div class="glass-empty-box" style="grid-column:1/-1;"><p>لا توجد نتائج مطابقة</p></div>';
          }
        });
      }, 350);
    });
  }

  // -------------------------------------------------------------
  // LIBRARY: FAVORITES & WATCHLIST
  // -------------------------------------------------------------
  if (favSubTabs) {
    favSubTabs.addEventListener('click', function (e) {
      var pill = e.target.closest('.cat-pill');
      if (!pill) return;
      favSubTabs.querySelectorAll('.cat-pill').forEach(function (el) { el.classList.remove('active'); });
      pill.classList.add('active');
      state.favSubTab = pill.dataset.sub;
      loadLibrary();
    });
  }

  function loadLibrary() {
    if (state.favSubTab === 'channels') {
      if (watchlistGrid) watchlistGrid.style.display = 'none';
      if (favoritesGrid) favoritesGrid.style.display = 'grid';
      loadChannelsFavorites();
    } else {
      if (favoritesGrid) favoritesGrid.style.display = 'none';
      if (watchlistGrid) watchlistGrid.style.display = 'grid';
      loadWatchlist();
    }
  }

  function loadChannelsFavorites() {
    if (!favoritesGrid) return;
    favoritesGrid.innerHTML = '';
    if (state.guestFavorites.length === 0) {
      if (favoritesEmpty) favoritesEmpty.style.display = 'block';
    } else {
      if (favoritesEmpty) favoritesEmpty.style.display = 'none';
      state.guestFavorites.forEach(function (ch) {
        favoritesGrid.appendChild(createChannelCard(ch, true));
      });
    }
  }

  function loadWatchlist() {
    if (!watchlistGrid) return;
    watchlistGrid.innerHTML = '';
    if (state.guestWatchlist.length === 0) {
      if (favoritesEmpty) favoritesEmpty.style.display = 'block';
    } else {
      if (favoritesEmpty) favoritesEmpty.style.display = 'none';
      state.guestWatchlist.forEach(function (item) {
        watchlistGrid.appendChild(createVODPosterCard(item));
      });
    }
  }

  // -------------------------------------------------------------
  // CHANNELS ENGINE (LIVE TV)
  // -------------------------------------------------------------
  function isChannelFav(id) {
    return state.guestFavorites.some(function (ch) { return ch.id == id; });
  }

  function toggleFavorite(channelObj, btnEl) {
    var id = channelObj.id;
    var idx = state.guestFavorites.findIndex(function (ch) { return ch.id == id; });
    if (idx >= 0) {
      state.guestFavorites.splice(idx, 1);
      if (btnEl) btnEl.classList.remove('fav-active');
      showToast(t('toast_fav_removed'));
    } else {
      state.guestFavorites.push(channelObj);
      if (btnEl) btnEl.classList.add('fav-active');
      showToast(t('toast_fav_added'));
    }
    localStorage.setItem('bitlive_guest_favs', JSON.stringify(state.guestFavorites));
    if (state.activeTab === 'favorites' && state.favSubTab === 'channels') {
      loadChannelsFavorites();
    }
  }

  function createChannelCard(ch, isFavView) {
    var card = document.createElement('div');
    card.className = 'glass-channel-card';
    var isFav = isChannelFav(ch.id) || isFavView;
    var playerUrl = ch.url || ('player.php?token=' + (ch.token || ''));
    if (playerUrl.indexOf('player.php?') === 0) {
      playerUrl += '&lang=' + encodeURIComponent(state.lang);
    }

    var mediaBox = document.createElement('div');
    mediaBox.className = 'card-media-box';

    var liveBadge = document.createElement('div');
    liveBadge.className = 'card-live-indicator';
    liveBadge.innerHTML = '<i class="fas fa-circle"></i> <span>LIVE</span>';
    mediaBox.appendChild(liveBadge);

    if (ch.category) {
      var catTag = document.createElement('div');
      catTag.className = 'card-category-tag';
      var localizedCat = (CAT_I18N[state.lang] && CAT_I18N[state.lang][ch.category]) ? CAT_I18N[state.lang][ch.category] : null;
    var catDisplay = localizedCat || (CAT_I18N[state.lang] && CAT_I18N[state.lang].general) || (ch.cat_name ? ch.cat_name.replace(/^[\p{Emoji}\s]+/u, '') : ch.category);
      catTag.textContent = catDisplay;
      mediaBox.appendChild(catTag);
    }

    if (ch.cover_image) {
      var img = document.createElement('img');
      img.src = ch.cover_image;
      img.alt = ch.name;
      img.loading = 'lazy';
      img.onerror = function () {
        this.style.display = 'none';
        this.nextElementSibling && (this.nextElementSibling.style.display = 'flex');
      };
      mediaBox.appendChild(img);

      var phFallback = document.createElement('div');
      phFallback.className = 'card-media-placeholder';
      phFallback.style.display = 'none';
      phFallback.innerHTML = '<i class="fas fa-tv"></i><span>' + escapeHtml(ch.name) + '</span>';
      mediaBox.appendChild(phFallback);
    } else {
      var ph = document.createElement('div');
      ph.className = 'card-media-placeholder';
      ph.innerHTML = '<i class="fas fa-tv"></i><span>' + escapeHtml(ch.name) + '</span>';
      mediaBox.appendChild(ph);
    }

    var playOverlay = document.createElement('a');
    playOverlay.href = playerUrl;
    playOverlay.className = 'card-play-overlay';
    playOverlay.innerHTML = '<div class="play-round-badge"><i class="fas fa-play"></i></div>';
    mediaBox.appendChild(playOverlay);
    card.appendChild(mediaBox);

    var detailsBox = document.createElement('div');
    detailsBox.className = 'card-details-box';
    var title = document.createElement('h3');
    title.className = 'card-title-text';
    title.textContent = ch.name;
    detailsBox.appendChild(title);

    var actions = document.createElement('div');
    actions.className = 'card-actions-strip';
    var favBtn = document.createElement('button');
    favBtn.className = 'card-icon-action' + (isFav ? ' fav-active' : '');
    favBtn.innerHTML = '<i class="fas fa-heart"></i>';
    favBtn.title = t('nav_favorites');
    favBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      toggleFavorite(ch, favBtn);
    });
    actions.appendChild(favBtn);
    detailsBox.appendChild(actions);
    card.appendChild(detailsBox);

    card.addEventListener('click', function (e) {
      if (!e.target.closest('.card-actions-strip')) {
        window.location.href = playerUrl;
      }
    });

    return card;
  }

  function loadChannels(append) {
    if (state.loading) return;
    if (!append) {
      state.page = 1;
      state.hasMore = true;
      if (endMessage) endMessage.style.display = 'none';
      if (emptyState) emptyState.style.display = 'none';
    }
    if (!state.hasMore && append) return;

    state.loading = true;
    if (append) {
      if (loadingIndicator) loadingIndicator.style.display = 'flex';
    } else {
      if (channelsGrid) channelsGrid.innerHTML = '';
    }

    api({
      action: 'channels',
      page: state.page,
      per_page: state.perPage,
      category: state.category,
      search: state.search
    }, function (data) {
      state.loading = false;
      if (loadingIndicator) loadingIndicator.style.display = 'none';

      if (!append && channelsGrid) channelsGrid.innerHTML = '';
      if (!data || !data.channels) {
        if (!append && emptyState) emptyState.style.display = 'block';
        return;
      }

      state.hasMore = data.pagination.has_more;
      if (resultCountEl) {
        resultCountEl.textContent = data.pagination.total + ' ' + t('channels_count');
      }
      if (totalCountEl && !append && state.category === 'all') {
        totalCountEl.textContent = data.pagination.total + '+';
      }

      if (data.channels.length === 0 && !append) {
        if (emptyState) emptyState.style.display = 'block';
        return;
      }

      var fragment = document.createDocumentFragment();
      data.channels.forEach(function (ch) {
        fragment.appendChild(createChannelCard(ch, false));
      });

      if (channelsGrid) channelsGrid.appendChild(fragment);

      if (!append && homeFeaturedGrid && state.category === 'all' && !state.search) {
        homeFeaturedGrid.innerHTML = '';
        var featuredSlice = data.channels.slice(0, 8);
        featuredSlice.forEach(function (ch) {
          homeFeaturedGrid.appendChild(createChannelCard(ch, false));
        });
      }

      if (!state.hasMore) {
        if (endMessage) endMessage.style.display = 'block';
      } else {
        state.page = data.pagination.page + 1;
      }
    });
  }

  function renderCategoryPills(categories) {
    state.categories = categories;

    function buildPills(container) {
      if (!container) return;
      container.innerHTML = '';

      var allBtn = document.createElement('button');
      allBtn.className = 'cat-pill' + (state.category === 'all' ? ' active' : '');
      allBtn.setAttribute('data-slug', 'all');
      allBtn.innerHTML = '<i class="fas fa-th-large"></i> <span>' + t('cat_all') + '</span>';
      container.appendChild(allBtn);

      categories.forEach(function (cat) {
        var btn = document.createElement('button');
        btn.className = 'cat-pill' + (state.category === cat.slug ? ' active' : '');
        btn.setAttribute('data-slug', cat.slug);

        var displayName = (CAT_I18N[state.lang] && CAT_I18N[state.lang][cat.slug]) ? CAT_I18N[state.lang][cat.slug] : cat.name;
        btn.innerHTML = 
          '<i class="fas fa-' + (cat.icon || 'tv') + '"></i> ' +
          '<span>' + escapeHtml(displayName) + '</span> ' +
          '<span class="cat-badge-count">' + cat.count + '</span>';

        container.appendChild(btn);
      });
    }

    buildPills(categoryTabs);
    buildPills(homeCategoriesRow);

    // Populate channelFilterMenu dropdown
    if (channelFilterMenu) {
      channelFilterMenu.innerHTML = '';
      var allItem = document.createElement('div');
      allItem.className = 'filter-menu-item' + (state.category === 'all' ? ' active' : '');
      allItem.setAttribute('data-slug', 'all');
      allItem.innerHTML = '<span><i class="fas fa-th-large" style="color:var(--accent);margin-inline-end:6px;"></i> ' + t('cat_all') + '</span>';
      allItem.addEventListener('click', function () {
        selectCategory('all', t('cat_all'));
      });
      channelFilterMenu.appendChild(allItem);

      categories.forEach(function (cat) {
        var displayName = (CAT_I18N[state.lang] && CAT_I18N[state.lang][cat.slug]) ? CAT_I18N[state.lang][cat.slug] : cat.name;
        var item = document.createElement('div');
        item.className = 'filter-menu-item' + (state.category === cat.slug ? ' active' : '');
        item.setAttribute('data-slug', cat.slug);
        item.innerHTML = '<span><i class="fas fa-' + (cat.icon || 'tv') + '" style="margin-inline-end:6px;"></i> ' + escapeHtml(displayName) + '</span><span class="cat-badge-count" style="font-size:0.7rem;opacity:0.7;">' + cat.count + '</span>';
        item.addEventListener('click', function () {
          selectCategory(cat.slug, displayName);
        });
        channelFilterMenu.appendChild(item);
      });
    }
  }

  function selectCategory(slug, labelText) {
    state.category = slug;
    state.search = '';
    if (searchInput) {
      searchInput.value = '';
      if (searchClearBtn) searchClearBtn.style.display = 'none';
    }
    if (channelFilterLabel) {
      channelFilterLabel.textContent = labelText || t('cat_all');
    }
    closeAllFilterMenus();
    if (channelFilterMenu) {
      channelFilterMenu.querySelectorAll('.filter-menu-item').forEach(function (el) {
        el.classList.toggle('active', el.getAttribute('data-slug') === slug);
      });
    }
    document.querySelectorAll('.cat-pill').forEach(function (p) {
      p.classList.toggle('active', p.getAttribute('data-slug') === slug);
    });
    loadChannels(false);
  }

  function loadCategories() {
    api({ action: 'categories' }, function (cats) {
      if (cats) renderCategoryPills(cats);
    });
  }

  // --- Sticky Filter Dropdown Handlers ---
  function closeAllFilterMenus() {
    if (channelFilterMenu) channelFilterMenu.classList.remove('active');
    if (movieFilterMenu) movieFilterMenu.classList.remove('active');
    if (seriesFilterMenu) seriesFilterMenu.classList.remove('active');
  }

  if (channelFilterBtn && channelFilterMenu) {
    channelFilterBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      var wasActive = channelFilterMenu.classList.contains('active');
      closeAllFilterMenus();
      if (!wasActive) channelFilterMenu.classList.add('active');
    });
  }

  if (movieFilterBtn && movieFilterMenu) {
    movieFilterBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      var wasActive = movieFilterMenu.classList.contains('active');
      closeAllFilterMenus();
      if (!wasActive) movieFilterMenu.classList.add('active');
    });

    movieFilterMenu.querySelectorAll('.filter-menu-item').forEach(function (item) {
      item.addEventListener('click', function () {
        var sub = this.getAttribute('data-sub');
        state.movieCategory = sub;
        if (movieFilterLabel) movieFilterLabel.textContent = this.textContent.trim();
        movieFilterMenu.querySelectorAll('.filter-menu-item').forEach(function (el) { el.classList.remove('active'); });
        this.classList.add('active');
        if (movieCategoryTabs) {
          movieCategoryTabs.querySelectorAll('.cat-pill').forEach(function (p) {
            p.classList.toggle('active', p.getAttribute('data-sub') === sub);
          });
        }
        closeAllFilterMenus();
        loadMovies(false);
      });
    });
  }

  if (seriesFilterBtn && seriesFilterMenu) {
    seriesFilterBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      var wasActive = seriesFilterMenu.classList.contains('active');
      closeAllFilterMenus();
      if (!wasActive) seriesFilterMenu.classList.add('active');
    });

    seriesFilterMenu.querySelectorAll('.filter-menu-item').forEach(function (item) {
      item.addEventListener('click', function () {
        var sub = this.getAttribute('data-sub');
        state.seriesCategory = sub;
        if (seriesFilterLabel) seriesFilterLabel.textContent = this.textContent.trim();
        seriesFilterMenu.querySelectorAll('.filter-menu-item').forEach(function (el) { el.classList.remove('active'); });
        this.classList.add('active');
        if (seriesCategoryTabs) {
          seriesCategoryTabs.querySelectorAll('.cat-pill').forEach(function (p) {
            p.classList.toggle('active', p.getAttribute('data-sub') === sub);
          });
        }
        closeAllFilterMenus();
        loadSeries(false);
      });
    });
  }

  document.addEventListener('click', function (e) {
    if (!e.target.closest('.filter-dropdown-wrap')) {
      closeAllFilterMenus();
    }
  });

  // --- Channel Search ---
  var searchTimeout;
  if (searchInput) {
    searchInput.addEventListener('input', function () {
      var val = searchInput.value.trim();
      if (searchClearBtn) searchClearBtn.style.display = val.length > 0 ? 'flex' : 'none';

      clearTimeout(searchTimeout);
      searchTimeout = setTimeout(function () {
        state.search = val;
        state.category = 'all';
        if (channelFilterLabel) channelFilterLabel.textContent = t('cat_all');
        document.querySelectorAll('.cat-pill').forEach(function (p) {
          p.classList.toggle('active', p.getAttribute('data-slug') === 'all');
        });
        loadChannels(false);
      }, 320);
    });
  }

  if (searchClearBtn) {
    searchClearBtn.addEventListener('click', function () {
      if (searchInput) searchInput.value = '';
      searchClearBtn.style.display = 'none';
      state.search = '';
      if (channelFilterLabel) channelFilterLabel.textContent = t('cat_all');
      loadChannels(false);
    });
  }

  function handleCategoryClick(e) {
    var pill = e.target.closest('.cat-pill');
    if (!pill) return;

    var slug = pill.getAttribute('data-slug');
    var label = pill.querySelector('span') ? pill.querySelector('span').textContent : t('cat_all');
    selectCategory(slug, label);

    if (e.currentTarget === homeCategoriesRow) {
      switchTab('channels');
    }
  }

  if (categoryTabs) categoryTabs.addEventListener('click', handleCategoryClick);
  if (homeCategoriesRow) homeCategoriesRow.addEventListener('click', handleCategoryClick);

  // --- Infinite Scroll Sentinels ---
  if (loadMoreSentinel) {
    var chObserver = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting && state.hasMore && !state.loading && state.activeTab === 'channels') {
          loadChannels(true);
        }
      });
    }, { rootMargin: '250px' });
    chObserver.observe(loadMoreSentinel);
  }

  if (loadMoreMoviesSentinel) {
    var movObserver = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting && state.movieHasMore && !state.movieLoading && state.activeTab === 'movies') {
          loadMovies(true);
        }
      });
    }, { rootMargin: '250px' });
    movObserver.observe(loadMoreMoviesSentinel);
  }

  if (loadMoreSeriesSentinel) {
    var serObserver = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting && state.seriesHasMore && !state.seriesLoading && state.activeTab === 'series') {
          loadSeries(true);
        }
      });
    }, { rootMargin: '250px' });
    serObserver.observe(loadMoreSeriesSentinel);
  }

  // -------------------------------------------------------------
  // SETTINGS & EVENT LISTENERS
  // -------------------------------------------------------------
  // Language selector dropdown
  var langSelect = document.getElementById('appLangSelect');
  if (langSelect) {
    langSelect.addEventListener('change', function () {
      applyLanguage(this.value);
      showToast(t('toast_lang_changed'));
    });
  }

  // Legacy support for lang-btn elements (if any)
  document.querySelectorAll('.lang-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      applyLanguage(this.getAttribute('data-lang'));
      showToast(t('toast_lang_changed'));
    });
  });

  document.querySelectorAll('.accent-dot').forEach(function (dot) {
    dot.addEventListener('click', function () {
      applyAccent(this.getAttribute('data-accent-name'));
    });
  });

  if (openTermsBtn && termsModal) {
    openTermsBtn.addEventListener('click', function (e) {
      e.preventDefault();
      termsModal.classList.add('active');
    });
  }

  if (closeTermsModal && termsModal) {
    closeTermsModal.addEventListener('click', function () {
      termsModal.classList.remove('active');
    });
  }

  if (termsModal) {
    termsModal.addEventListener('click', function (e) {
      if (e.target === termsModal) termsModal.classList.remove('active');
    });
  }

  if (clearCacheBtn) {
    clearCacheBtn.addEventListener('click', function () {
      localStorage.removeItem('bitlive_guest_favs');
      localStorage.removeItem('bitlive_guest_watchlist');
      localStorage.removeItem('bitlive_progress');
      if ('caches' in window) {
        caches.keys().then(function (names) {
          names.forEach(function (name) { caches.delete(name); });
        });
      }
      showToast(t('cache_cleared'));
      setTimeout(function () { window.location.reload(); }, 700);
    });
  }

  // Quick Stream Source Settings listeners
  var quickSaveBtn = document.getElementById('quickSaveSourceBtn');
  var quickTestBtn = document.getElementById('quickTestSourceBtn');
  var quickInput = document.getElementById('quickSourceInput');
  var quickNotice = document.getElementById('quickSourceNotice');
  var quickStatusText = document.getElementById('settingsSourceStatusText');

  if (quickSaveBtn && quickInput) {
    quickSaveBtn.addEventListener('click', function () {
      var url = quickInput.value.trim();
      quickSaveBtn.disabled = true;
      quickSaveBtn.innerHTML = '<i class="fas fa-spinner fa-spin"></i> حفظ...';
      if (quickNotice) quickNotice.style.display = 'none';

      var xhr = new XMLHttpRequest();
      xhr.open('POST', 'api.php?action=save_source', true);
      xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
      xhr.onload = function () {
        quickSaveBtn.disabled = false;
        quickSaveBtn.innerHTML = '<i class="fas fa-save"></i> حفظ';
        try {
          var res = JSON.parse(xhr.responseText);
          if (quickNotice) {
            quickNotice.style.display = 'block';
            if (res.success) {
              quickNotice.style.background = 'rgba(34, 197, 94, 0.15)';
              quickNotice.style.color = '#4ade80';
              quickNotice.innerHTML = '<i class="fas fa-check-circle"></i> ' + (res.message || 'تم حفظ المصدر بنجاح!');
              if (quickStatusText) quickStatusText.textContent = url ? 'المصدر متصل ومربوط بحسابك 🟢' : 'لم يتم إضافة مصدر بعد 🔴';
              showToast('تم حفظ وربط المصدر بحسابك');
            } else {
              quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
              quickNotice.style.color = '#f87171';
              quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> ' + (res.message || res.error || 'فشل حفظ المصدر');
            }
          }
        } catch (e) {
          if (quickNotice) {
            quickNotice.style.display = 'block';
            quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
            quickNotice.style.color = '#f87171';
            quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> حدث خطأ في الاستجابة';
          }
        }
      };
      xhr.onerror = function () {
        quickSaveBtn.disabled = false;
        quickSaveBtn.innerHTML = '<i class="fas fa-save"></i> حفظ';
        if (quickNotice) {
          quickNotice.style.display = 'block';
          quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
          quickNotice.style.color = '#f87171';
          quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> تعذر إرسال الطلب';
        }
      };
      xhr.send('source_url=' + encodeURIComponent(url));
    });
  }

  if (quickTestBtn && quickInput) {
    quickTestBtn.addEventListener('click', function () {
      var url = quickInput.value.trim();
      if (!url) {
        if (quickNotice) {
          quickNotice.style.display = 'block';
          quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
          quickNotice.style.color = '#f87171';
          quickNotice.innerHTML = '<i class="fas fa-exclamation-circle"></i> أدخل الرابط أولاً للاختبار';
        }
        return;
      }
      quickTestBtn.disabled = true;
      quickTestBtn.innerHTML = '<i class="fas fa-spinner fa-spin"></i>';
      if (quickNotice) {
        quickNotice.style.display = 'block';
        quickNotice.style.background = 'rgba(255, 255, 255, 0.06)';
        quickNotice.style.color = '#fff';
        quickNotice.innerHTML = '<i class="fas fa-circle-notch fa-spin"></i> جاري فحص الرابط...';
      }

      var xhr = new XMLHttpRequest();
      xhr.open('POST', 'api.php?action=test_source', true);
      xhr.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
      xhr.onload = function () {
        quickTestBtn.disabled = false;
        quickTestBtn.innerHTML = '<i class="fas fa-vial"></i> اختبار';
        try {
          var res = JSON.parse(xhr.responseText);
          if (quickNotice) {
            if (res.success && res.data) {
              quickNotice.style.background = 'rgba(34, 197, 94, 0.15)';
              quickNotice.style.color = '#4ade80';
              quickNotice.innerHTML = '<i class="fas fa-check-circle"></i> <strong>اتصال ناجح!</strong> الإضافة: ' + (res.data.name || 'Torrentio') + ' (v' + (res.data.version || '1.0') + ')';
            } else {
              quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
              quickNotice.style.color = '#f87171';
              quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> <strong>فشل الاتصال:</strong> ' + (res.error || (res.data && res.data.error) || 'رابط غير صالح');
            }
          }
        } catch (e) {
          if (quickNotice) {
            quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
            quickNotice.style.color = '#f87171';
            quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> خطأ أثناء الفحص';
          }
        }
      };
      xhr.onerror = function () {
        quickTestBtn.disabled = false;
        quickTestBtn.innerHTML = '<i class="fas fa-vial"></i> اختبار';
        if (quickNotice) {
          quickNotice.style.background = 'rgba(239, 68, 68, 0.15)';
          quickNotice.style.color = '#f87171';
          quickNotice.innerHTML = '<i class="fas fa-times-circle"></i> تعذر الاتصال بالسيرفر';
        }
      };
      xhr.send('source_url=' + encodeURIComponent(url));
    });
  }

  window.addEventListener('beforeinstallprompt', function (e) {
    e.preventDefault();
    state.deferredPrompt = e;
    if (installAppRow) {
      installAppRow.style.display = 'flex';
      installAppRow.addEventListener('click', function () {
        if (state.deferredPrompt) {
          state.deferredPrompt.prompt();
          state.deferredPrompt.userChoice.then(function (choice) {
            if (choice.outcome === 'accepted') showToast(t('toast_installed'));
            state.deferredPrompt = null;
          });
        }
      });
    }
  });

  // Action links
  document.querySelectorAll('[data-action="go-home"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('home'); });
  });
  document.querySelectorAll('[data-action="go-channels"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('channels'); });
  });
  document.querySelectorAll('[data-action="go-movies"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('movies'); });
  });
  document.querySelectorAll('[data-action="go-series"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('series'); });
  });
  document.querySelectorAll('[data-action="go-favorites"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('favorites'); });
  });
  document.querySelectorAll('[data-action="go-settings"]').forEach(function (btn) {
    btn.addEventListener('click', function (e) { e.preventDefault(); switchTab('settings'); });
  });

  if (bottomNav) {
    bottomNav.addEventListener('click', function (e) {
      var item = e.target.closest('.nav-item-btn');
      if (!item) return;
      var tab = item.getAttribute('data-tab');
      if (tab) switchTab(tab);
    });
  }

  // -------------------------------------------------------------
  // INITIALIZATION
  // -------------------------------------------------------------
  function initApp() {
    try {
      applyLanguage(state.lang);
      applyAccent(state.accent);
      loadCategories();
      loadChannels(false);
      loadMovies(false);
      loadContinueWatching();
    } catch (err) {
      console.error('App init error:', err);
    } finally {
      setTimeout(function () {
        if (splashEl) {
          splashEl.classList.add('fade-out');
          setTimeout(function () { splashEl.style.display = 'none'; }, 650);
        }
      }, 750);
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initApp);
  } else {
    initApp();
  }

})();
