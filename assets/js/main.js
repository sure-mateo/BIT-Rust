(function () {
    'use strict';

    // --- Globals ---
    var LOGGED_IN = typeof APP_USER !== 'undefined' && APP_USER === true;
    var USER_ID = typeof APP_USER_ID !== 'undefined' ? APP_USER_ID : 0;

    // --- Cursor glow ---
    var mx = 0, my = 0;
    document.addEventListener('mousemove', function (e) {
        mx = e.clientX; my = e.clientY;
        var g = document.querySelector('.cursor-glow');
        if (g) g.style.setProperty('--mx', mx + 'px'), g.style.setProperty('--my', my + 'px');
    });

    // --- Security ---
    document.addEventListener('contextmenu', function (e) { e.preventDefault() });
    document.addEventListener('keydown', function (e) {
        if (e.key === 'F12' || (e.ctrlKey && e.shiftKey && (e.key === 'I' || e.key === 'J' || e.key === 'C')) || (e.ctrlKey && e.key === 'U')) {
            e.preventDefault(); e.stopPropagation(); return false;
        }
    });

    // --- Particles ---
    var p = document.getElementById('particles');
    if (p) {
        for (var i = 0; i < 30; i++) {
            var d = document.createElement('div');
            d.className = 'particle';
            d.style.left = Math.random() * 100 + '%';
            d.style.width = d.style.height = (Math.random() * 3 + 2) + 'px';
            d.style.animationDuration = (Math.random() * 15 + 10) + 's';
            d.style.animationDelay = Math.random() * 15 + 's';
            p.appendChild(d);
        }
    }

    // --- Scroll buttons ---
    var sc = document.getElementById('scrollChannels');
    sc && sc.addEventListener('click', function (e) {
        e.preventDefault();
        document.getElementById('channels-section').scrollIntoView({ behavior: 'smooth' });
    });
    var si = document.querySelector('.scroll-indicator');
    si && si.addEventListener('click', function () {
        document.getElementById('channels-section').scrollIntoView({ behavior: 'smooth' });
    });

    // ============================================================
    //  CHANNEL APP
    // ============================================================

    var grid = document.getElementById('channelsGrid');
    var sentinel = document.getElementById('loadMoreSentinel');
    var loadingEl = document.getElementById('loadingIndicator');
    var emptyEl = document.getElementById('emptyState');
    var catContainer = document.getElementById('categoryTabs');
    var searchInput = document.getElementById('searchInput');
    var resultCountEl = document.getElementById('resultCount');
    var endMsg = document.getElementById('endMessage');

    var playlistModal = document.getElementById('playlistModal');
    var playlistModalBody = document.getElementById('playlistModalBody');
    var closePlaylistModal = document.getElementById('closePlaylistModal');
    var createFromModal = document.getElementById('createFromModal');

    if (!grid) return;

    var page = 1, category = 'all', search = '';
    var hasMore = true, loading = false, total = 0;
    var imgObs, pendingPlaylistChannel = 0;

    // --- Image lazy observer ---
    function initImgObs() {
        imgObs = new IntersectionObserver(function (entries) {
            entries.forEach(function (e) {
                if (e.isIntersecting) {
                    var img = e.target;
                    if (img.dataset.src) { img.src = img.dataset.src; img.removeAttribute('data-src'); }
                    imgObs.unobserve(img);
                }
            });
        }, { rootMargin: '200px' });
    }

    function watchImg(img) { if (imgObs) imgObs.observe(img); }

    // --- API helper ---
    function api(params, cb) {
        var q = [];
        for (var k in params) {
            if (params.hasOwnProperty(k)) q.push(encodeURIComponent(k) + '=' + encodeURIComponent(params[k]));
        }
        var x = new XMLHttpRequest();
        x.open('GET', 'api.php?' + q.join('&'), true);
        x.onload = function () {
            try { var d = JSON.parse(x.responseText); cb(d.success ? d.data : null); }
            catch (e) { cb(null); }
        };
        x.onerror = function () { cb(null) };
        x.send();
    }

    // --- User API helper ---
    function userApi(params, cb) {
        var q = [];
        for (var k in params) {
            if (params.hasOwnProperty(k)) q.push(encodeURIComponent(k) + '=' + encodeURIComponent(params[k]));
        }
        var x = new XMLHttpRequest();
        var isPost = typeof params.action === 'string' && ['toggle_favorite', 'add_to_playlist', 'remove_from_playlist', 'delete_playlist', 'add_history', 'create_playlist'].indexOf(params.action) >= 0;
        if (isPost) {
            x.open('POST', 'ajax-user.php', true);
            x.setRequestHeader('Content-Type', 'application/x-www-form-urlencoded');
        } else {
            x.open('GET', 'ajax-user.php?' + q.join('&'), true);
        }
        x.onload = function () {
            try { var d = JSON.parse(x.responseText); cb(d.success ? (d.data || d) : null); }
            catch (e) { cb(null); }
        };
        x.onerror = function () { cb(null) };
        x.send(isPost ? q.join('&') : null);
    }

    // --- Render one card ---
    function card(ch) {
        var a = document.createElement('a');
        a.href = ch.url;
        a.className = 'channel-card';
        a.style.setProperty('--delay', '0s');

        var imgDiv = document.createElement('div');
        imgDiv.className = 'channel-card-image';
        imgDiv.appendChild(document.createElement('div')).className = 'channel-shine';

        if (ch.cover_image) {
            var img = document.createElement('img');
            img.className = 'lazy-img';
            img.dataset.src = ch.cover_image;
            img.alt = ch.name;
            img.loading = 'lazy';
            watchImg(img);
            imgDiv.appendChild(img);
        } else {
            var ph = document.createElement('div');
            ph.className = 'channel-card-placeholder';
            ph.innerHTML = '<i class="fas fa-tv"></i><span>' + esc(ch.name) + '</span>';
            imgDiv.appendChild(ph);
        }

        // Category badge
        if (ch.cat_name) {
            var catBadge = document.createElement('div');
            catBadge.className = 'card-cat-badge';
            catBadge.textContent = ch.cat_name.replace(/^[^\s]+\s/, ''); // remove emoji
            imgDiv.appendChild(catBadge);
        }

        var ov = document.createElement('div');
        ov.className = 'channel-card-overlay';
        ov.innerHTML = '<span class="play-btn"><i class="fas fa-play"></i> مشاهدة</span>';
        imgDiv.appendChild(ov);

        var badge = document.createElement('div');
        badge.className = 'live-badge';
        badge.innerHTML = '<i class="fas fa-circle"></i> مباشر';
        imgDiv.appendChild(badge);

        a.appendChild(imgDiv);

        var body = document.createElement('div');
        body.className = 'channel-card-body';
        var h3 = document.createElement('h3');
        h3.textContent = ch.name;
        body.appendChild(h3);
        a.appendChild(body);

        // User action buttons (if logged in)
        if (LOGGED_IN) {
            var actions = document.createElement('div');
            actions.className = 'card-actions';

            var favBtn = document.createElement('button');
            favBtn.className = 'card-action-btn card-fav-btn';
            favBtn.dataset.id = ch.id;
            favBtn.innerHTML = '<i class="far fa-heart"></i>';
            favBtn.title = 'المفضلة';
            favBtn.addEventListener('click', function (e) {
                e.preventDefault(); e.stopPropagation();
                toggleFav(this, ch.id);
            });
            actions.appendChild(favBtn);

            var plBtn = document.createElement('button');
            plBtn.className = 'card-action-btn card-pl-btn';
            plBtn.dataset.id = ch.id;
            plBtn.innerHTML = '<i class="fas fa-plus"></i>';
            plBtn.title = 'أضف إلى قائمة';
            plBtn.addEventListener('click', function (e) {
                e.preventDefault(); e.stopPropagation();
                openPlaylistModal(ch.id);
            });
            actions.appendChild(plBtn);

            a.appendChild(actions);
        }

        return a;
    }

    function esc(s) { var d = document.createElement('div'); d.textContent = s; return d.innerHTML; }

    // --- Favorite toggle ---
    function toggleFav(btn, channelId) {
        if (!LOGGED_IN) { location.href = 'login.php'; return; }
        userApi({ action: 'toggle_favorite', channel_id: channelId }, function (data) {
            if (data && data.favorited) {
                btn.classList.add('on');
                btn.innerHTML = '<i class="fas fa-heart"></i>';
            } else {
                btn.classList.remove('on');
                btn.innerHTML = '<i class="far fa-heart"></i>';
            }
        });
    }

    // --- Playlist modal ---
    function openPlaylistModal(channelId) {
        if (!LOGGED_IN) { location.href = 'login.php'; return; }
        pendingPlaylistChannel = channelId;
        playlistModalBody.innerHTML = '<div class="modal-loading"><i class="fas fa-spinner fa-spin"></i> جاري التحميل...</div>';
        playlistModal.style.display = 'flex';
        loadPlaylistModal();
    }

    function loadPlaylistModal() {
        userApi({ action: 'get_playlists' }, function (data) {
            if (!data || data.length === 0) {
                playlistModalBody.innerHTML = '<div class="modal-empty"><i class="fas fa-list"></i><p>لا توجد قوائم، أنشئ واحدة</p></div>';
                return;
            }
            var html = '';
            data.forEach(function (pl) {
                html += '<div class="pl-modal-item" data-id="' + pl.id + '">';
                html += '<div class="pl-modal-info"><strong>' + esc(pl.name) + '</strong><span>' + pl.channel_count + ' قناة</span></div>';
                html += '<button class="pl-modal-add"><i class="fas fa-plus"></i></button>';
                html += '</div>';
            });
            playlistModalBody.innerHTML = html;

            playlistModalBody.querySelectorAll('.pl-modal-add').forEach(function (btn) {
                btn.addEventListener('click', function (e) {
                    var item = e.target.closest('.pl-modal-item');
                    var plId = item.dataset.id;
                    userApi({ action: 'add_to_playlist', playlist_id: plId, channel_id: pendingPlaylistChannel }, function () {
                        closeModal();
                        showToast('تمت الإضافة إلى القائمة');
                    });
                });
            });
        });
    }

    if (closePlaylistModal) {
        closePlaylistModal.addEventListener('click', closeModal);
    }
    if (createFromModal) {
        createFromModal.addEventListener('click', function () {
            var name = prompt('اسم القائمة الجديدة:');
            if (!name || !name.trim()) return;
            userApi({ action: 'create_playlist', name: name.trim() }, function (data) {
                if (data) {
                    loadPlaylistModal();
                    // Also add to the new playlist
                    userApi({ action: 'add_to_playlist', playlist_id: data.id, channel_id: pendingPlaylistChannel }, function () {
                        showToast('تمت الإضافة إلى "' + data.name + '"');
                    });
                }
            });
        });
    }
    if (playlistModal) {
        playlistModal.addEventListener('click', function (e) {
            if (e.target === playlistModal) closeModal();
        });
    }

    function closeModal() {
        if (playlistModal) playlistModal.style.display = 'none';
        pendingPlaylistChannel = 0;
    }

    // --- Toast ---
    function showToast(msg) {
        var t = document.createElement('div');
        t.className = 'toast';
        t.textContent = msg;
        document.body.appendChild(t);
        setTimeout(function () { t.classList.add('show') }, 10);
        setTimeout(function () { t.classList.remove('show'); setTimeout(function () { t.remove() }, 300) }, 2500);
    }

    // --- Skeleton ---
    function skeletons(n) {
        var f = document.createDocumentFragment();
        for (var i = 0; i < n; i++) {
            var d = document.createElement('div');
            d.className = 'channel-card skeleton';
            d.innerHTML = '<div class="channel-card-image"><div class="skeleton-img"></div></div><div class="channel-card-body"><div class="skeleton-text"></div></div>';
            f.appendChild(d);
        }
        return f;
    }

    // --- Fetch & render channels ---
    function load(append) {
        if (loading) return;
        if (!append) { page = 1; hasMore = true; if (endMsg) endMsg.style.display = 'none'; }
        if (!hasMore && append) return;

        loading = true;
        if (append) {
            loadingEl.style.display = 'flex';
        } else {
            grid.innerHTML = '';
            grid.appendChild(skeletons(24));
        }

        api({ action: 'channels', page: page, per_page: 24, category: category, search: search }, function (data) {
            loading = false;
            loadingEl.style.display = 'none';

            if (!append) {
                grid.innerHTML = '';
                if (!data) {
                    emptyEl.style.display = 'block';
                    emptyEl.innerHTML = '<i class="fas fa-exclamation-circle fa-3x"></i><p>فشل تحميل القنوات</p>';
                    return;
                }
            } else {
                grid.querySelectorAll('.skeleton').forEach(function (s) { s.remove() });
            }

            if (!data) return;

            total = data.pagination.total;
            hasMore = data.pagination.has_more;
            if (resultCountEl) resultCountEl.textContent = total + ' قناة';

            if (data.channels.length === 0 && !append) {
                emptyEl.style.display = 'block';
                emptyEl.innerHTML = '<i class="fas fa-search fa-3x"></i><p>لا توجد قنوات</p>';
                return;
            }
            emptyEl.style.display = 'none';

            var f = document.createDocumentFragment();
            data.channels.forEach(function (ch) { f.appendChild(card(ch)) });
            grid.appendChild(f);
            grid.querySelectorAll('.lazy-img').forEach(function (img) { watchImg(img) });

            if (!hasMore) {
                if (endMsg) endMsg.style.display = 'block';
                loadingEl.style.display = 'none';
            } else {
                page = data.pagination.page + 1;
            }
        });
    }

    // --- Categories ---
    function loadCats() {
        api({ action: 'categories' }, function (data) {
            if (!data || !catContainer) return;
            var allTab = document.createElement('button');
            allTab.className = 'cat-tab active';
            allTab.dataset.slug = 'all';
            allTab.innerHTML = '<i class="fas fa-th-large"></i> الكل';
            catContainer.appendChild(allTab);

            data.forEach(function (cat) {
                var b = document.createElement('button');
                b.className = 'cat-tab';
                b.dataset.slug = cat.slug;
                b.innerHTML = '<i class="fas fa-' + (cat.icon || 'tv') + '"></i> ' + esc(cat.name) + ' <span class="cat-count">' + cat.count + '</span>';
                catContainer.appendChild(b);
            });

            catContainer.addEventListener('click', function (e) {
                var b = e.target.closest('.cat-tab');
                if (!b) return;
                catContainer.querySelectorAll('.cat-tab').forEach(function (t) { t.classList.remove('active') });
                b.classList.add('active');
                category = b.dataset.slug;
                search = '';
                if (searchInput) searchInput.value = '';
                load(false);
            });
        });
    }

    // --- Search ---
    if (searchInput) {
        var st;
        searchInput.addEventListener('input', function () {
            clearTimeout(st);
            st = setTimeout(function () {
                search = searchInput.value.trim();
                category = 'all';
                catContainer.querySelectorAll('.cat-tab').forEach(function (t) { t.classList.remove('active') });
                var at = catContainer.querySelector('.cat-tab[data-slug="all"]');
                if (at) at.classList.add('active');
                load(false);
            }, 300);
        });
    }

    // --- Infinite scroll ---
    if (sentinel) {
        var obs = new IntersectionObserver(function (entries) {
            entries.forEach(function (e) {
                if (e.isIntersecting && hasMore && !loading) load(true);
            });
        }, { rootMargin: '300px' });
        obs.observe(sentinel);
    }

    // --- Init ---
    initImgObs();
    loadCats();
    load(false);
})();
