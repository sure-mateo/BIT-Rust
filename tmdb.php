<?php
/**
 * TMDB (The Movie Database) Metadata Service for Bit V2.0
 * Handles Movies, Series, Seasons, Episodes, Genres, and Search
 */

if (!defined('TMDB_API_KEY')) {
    define('TMDB_API_KEY', '844dba0bfd8f3a4f3799f6130ef9e335');
}
define('TMDB_BASE_URL', 'https://api.themoviedb.org/3');
define('TMDB_IMG_URL', 'https://image.tmdb.org/t/p/w500');
define('TMDB_BACKDROP_URL', 'https://image.tmdb.org/t/p/w1280');

/**
 * Cache helper for TMDB responses to minimize network latency and prevent rate-limiting on ProFreeHost
 */
function tmdb_cache_get($key) {
    $cacheDir = __DIR__ . '/data/cache';
    if (!is_dir($cacheDir)) @mkdir($cacheDir, 0755, true);
    $file = $cacheDir . '/' . md5($key) . '.json';
    if (file_exists($file)) {
        $age = time() - filemtime($file);
        // Cache for 6 hours (21600 sec)
        if ($age < 21600) {
            $data = @file_get_contents($file);
            if ($data) return json_decode($data, true);
        }
    }
    return null;
}

function tmdb_cache_set($key, $data) {
    $cacheDir = __DIR__ . '/data/cache';
    if (!is_dir($cacheDir)) @mkdir($cacheDir, 0755, true);
    $file = $cacheDir . '/' . md5($key) . '.json';
    @file_put_contents($file, json_encode($data, JSON_UNESCAPED_UNICODE));
}

function tmdb_lang_map($code) {
    $map = [
        'ar' => 'ar-SA',
        'en' => 'en-US',
        'fr' => 'fr-FR',
        'es' => 'es-ES',
        'de' => 'de-DE',
        'tr' => 'tr-TR',
    ];
    return $map[$code] ?? ($code ?: 'ar-SA');
}

/**
 * Make an HTTP request to TMDB API
 */
function tmdb_request($endpoint, $params = []) {
    $rawLang = $params['language'] ?? 'ar';
    $params['language'] = tmdb_lang_map($rawLang);
    $shouldTryEnglish = in_array($rawLang, ['ar', 'ar-SA'], true);
    $params['api_key'] = TMDB_API_KEY;

    $cacheKey = $endpoint . '?' . http_build_query($params);
    $cached = tmdb_cache_get($cacheKey);
    if ($cached !== null) return $cached;

    $url = TMDB_BASE_URL . $endpoint . '?' . http_build_query($params);

    $ch = curl_init();
    curl_setopt_array($ch, [
        CURLOPT_URL => $url,
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_TIMEOUT => 10,
        CURLOPT_SSL_VERIFYPEER => true,
        CURLOPT_SSL_VERIFYHOST => 2,
        CURLOPT_USERAGENT => 'BitLive/2.0 (Media App)',
    ]);
    $response = curl_exec($ch);
    $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
    curl_close($ch);

    if ($httpCode === 200 && $response) {
        $data = json_decode($response, true);
        if ($data) {
            tmdb_cache_set($cacheKey, $data);
            return $data;
        }
    }

    // Fallback: try English if Arabic yielded no results or error
    if ($shouldTryEnglish) {
        $fallbackParams = $params;
        $fallbackParams['language'] = 'en-US';
        $urlFallback = TMDB_BASE_URL . $endpoint . '?' . http_build_query($fallbackParams);
        $ch = curl_init();
        curl_setopt_array($ch, [
            CURLOPT_URL => $urlFallback,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT => 8,
            CURLOPT_SSL_VERIFYPEER => true,
            CURLOPT_SSL_VERIFYHOST => 2,
        ]);
        $response = curl_exec($ch);
        curl_close($ch);
        if ($response) {
            $data = json_decode($response, true);
            if ($data) {
                tmdb_cache_set($endpoint . '?' . http_build_query($fallbackParams), $data);
                return $data;
            }
        }
    }

    return null;
}

/**
 * Format Movie Object
 */
function tmdb_format_movie($item) {
    return [
        'id' => $item['id'],
        'type' => 'movie',
        'title' => !empty($item['title']) ? $item['title'] : ($item['original_title'] ?? ''),
        'original_title' => $item['original_title'] ?? '',
        'overview' => $item['overview'] ?? '',
        'poster' => !empty($item['poster_path']) ? TMDB_IMG_URL . $item['poster_path'] : '',
        'backdrop' => !empty($item['backdrop_path']) ? TMDB_BACKDROP_URL . $item['backdrop_path'] : '',
        'release_date' => $item['release_date'] ?? '',
        'year' => !empty($item['release_date']) ? substr($item['release_date'], 0, 4) : '',
        'rating' => round($item['vote_average'] ?? 0, 1),
        'genre_ids' => $item['genre_ids'] ?? [],
    ];
}

/**
 * Format Series Object
 */
function tmdb_format_series($item) {
    return [
        'id' => $item['id'],
        'type' => 'series',
        'title' => !empty($item['name']) ? $item['name'] : ($item['original_name'] ?? ''),
        'original_title' => $item['original_name'] ?? '',
        'overview' => $item['overview'] ?? '',
        'poster' => !empty($item['poster_path']) ? TMDB_IMG_URL . $item['poster_path'] : '',
        'backdrop' => !empty($item['backdrop_path']) ? TMDB_BACKDROP_URL . $item['backdrop_path'] : '',
        'release_date' => $item['first_air_date'] ?? '',
        'year' => !empty($item['first_air_date']) ? substr($item['first_air_date'], 0, 4) : '',
        'rating' => round($item['vote_average'] ?? 0, 1),
        'genre_ids' => $item['genre_ids'] ?? [],
    ];
}

/**
 * Get Popular / Trending Movies
 */
function tmdb_get_movies($category = 'popular', $page = 1, $lang = 'ar', $genreId = null) {
    $endpoint = '/movie/popular';
    $params = ['page' => $page, 'language' => $lang];

    if ($category === 'trending') {
        $endpoint = '/trending/movie/week';
    } elseif ($category === 'top_rated') {
        $endpoint = '/movie/top_rated';
    } elseif ($category === 'now_playing') {
        $endpoint = '/movie/now_playing';
    }

    if ($genreId) {
        $endpoint = '/discover/movie';
        $params['with_genres'] = $genreId;
        $params['sort_by'] = 'popularity.desc';
    }

    $res = tmdb_request($endpoint, $params);
    if (!$res || empty($res['results'])) return ['items' => [], 'page' => 1, 'total_pages' => 1];

    $items = array_map('tmdb_format_movie', $res['results']);
    return [
        'items' => $items,
        'page' => $res['page'] ?? 1,
        'total_pages' => min($res['total_pages'] ?? 1, 50),
        'total_results' => $res['total_results'] ?? count($items),
    ];
}

/**
 * Get Popular / Trending Series
 */
function tmdb_get_series($category = 'popular', $page = 1, $lang = 'ar', $genreId = null) {
    $endpoint = '/tv/popular';
    $params = ['page' => $page, 'language' => $lang];

    if ($category === 'trending') {
        $endpoint = '/trending/tv/week';
    } elseif ($category === 'top_rated') {
        $endpoint = '/tv/top_rated';
    } elseif ($category === 'on_the_air') {
        $endpoint = '/tv/on_the_air';
    }

    if ($genreId) {
        $endpoint = '/discover/tv';
        $params['with_genres'] = $genreId;
        $params['sort_by'] = 'popularity.desc';
    }

    $res = tmdb_request($endpoint, $params);
    if (!$res || empty($res['results'])) return ['items' => [], 'page' => 1, 'total_pages' => 1];

    $items = array_map('tmdb_format_series', $res['results']);
    return [
        'items' => $items,
        'page' => $res['page'] ?? 1,
        'total_pages' => min($res['total_pages'] ?? 1, 50),
        'total_results' => $res['total_results'] ?? count($items),
    ];
}

/**
 * Get Movie Details (including IMDb ID for Stream Provider)
 */
function tmdb_get_movie_details($id, $lang = 'ar') {
    $res = tmdb_request("/movie/{$id}", [
        'language' => $lang,
        'append_to_response' => 'external_ids,videos,credits,similar',
    ]);
    if (!$res) return null;

    $imdbId = $res['external_ids']['imdb_id'] ?? ($res['imdb_id'] ?? '');

    // Extract trailer if available
    $trailerKey = '';
    if (!empty($res['videos']['results'])) {
        foreach ($res['videos']['results'] as $v) {
            if ($v['site'] === 'YouTube' && ($v['type'] === 'Trailer' || $v['type'] === 'Teaser')) {
                $trailerKey = $v['key'];
                break;
            }
        }
    }

    // Cast members
    $cast = [];
    if (!empty($res['credits']['cast'])) {
        $castSlice = array_slice($res['credits']['cast'], 0, 8);
        foreach ($castSlice as $c) {
            $cast[] = [
                'name' => $c['name'],
                'character' => $c['character'],
                'profile' => !empty($c['profile_path']) ? TMDB_IMG_URL . $c['profile_path'] : '',
            ];
        }
    }

    return [
        'id' => $res['id'],
        'imdb_id' => $imdbId,
        'type' => 'movie',
        'title' => !empty($res['title']) ? $res['title'] : $res['original_title'],
        'original_title' => $res['original_title'] ?? '',
        'overview' => $res['overview'] ?? '',
        'poster' => !empty($res['poster_path']) ? TMDB_IMG_URL . $res['poster_path'] : '',
        'backdrop' => !empty($res['backdrop_path']) ? TMDB_BACKDROP_URL . $res['backdrop_path'] : '',
        'release_date' => $res['release_date'] ?? '',
        'year' => !empty($res['release_date']) ? substr($res['release_date'], 0, 4) : '',
        'runtime' => $res['runtime'] ?? 0,
        'rating' => round($res['vote_average'] ?? 0, 1),
        'vote_count' => $res['vote_count'] ?? 0,
        'genres' => $res['genres'] ?? [],
        'trailer_key' => $trailerKey,
        'cast' => $cast,
        'similar' => !empty($res['similar']['results']) ? array_slice(array_map('tmdb_format_movie', $res['similar']['results']), 0, 6) : [],
    ];
}

/**
 * Get Series Details (including Seasons list and IMDb ID)
 */
function tmdb_get_series_details($id, $lang = 'ar') {
    $res = tmdb_request("/tv/{$id}", [
        'language' => $lang,
        'append_to_response' => 'external_ids,videos,credits,similar',
    ]);
    if (!$res) return null;

    $imdbId = $res['external_ids']['imdb_id'] ?? '';

    // Extract trailer
    $trailerKey = '';
    if (!empty($res['videos']['results'])) {
        foreach ($res['videos']['results'] as $v) {
            if ($v['site'] === 'YouTube') {
                $trailerKey = $v['key'];
                break;
            }
        }
    }

    // Seasons
    $seasons = [];
    if (!empty($res['seasons'])) {
        foreach ($res['seasons'] as $s) {
            if ($s['season_number'] === 0 && empty($s['episode_count'])) continue; // skip empty specials
            $seasons[] = [
                'id' => $s['id'],
                'season_number' => $s['season_number'],
                'name' => $s['name'],
                'episode_count' => $s['episode_count'],
                'air_date' => $s['air_date'] ?? '',
                'poster' => !empty($s['poster_path']) ? TMDB_IMG_URL . $s['poster_path'] : '',
            ];
        }
    }

    return [
        'id' => $res['id'],
        'imdb_id' => $imdbId,
        'type' => 'series',
        'title' => !empty($res['name']) ? $res['name'] : $res['original_name'],
        'original_title' => $res['original_name'] ?? '',
        'overview' => $res['overview'] ?? '',
        'poster' => !empty($res['poster_path']) ? TMDB_IMG_URL . $res['poster_path'] : '',
        'backdrop' => !empty($res['backdrop_path']) ? TMDB_BACKDROP_URL . $res['backdrop_path'] : '',
        'release_date' => $res['first_air_date'] ?? '',
        'year' => !empty($res['first_air_date']) ? substr($res['first_air_date'], 0, 4) : '',
        'number_of_seasons' => $res['number_of_seasons'] ?? 1,
        'number_of_episodes' => $res['number_of_episodes'] ?? 0,
        'rating' => round($res['vote_average'] ?? 0, 1),
        'vote_count' => $res['vote_count'] ?? 0,
        'genres' => $res['genres'] ?? [],
        'trailer_key' => $trailerKey,
        'seasons' => $seasons,
        'similar' => !empty($res['similar']['results']) ? array_slice(array_map('tmdb_format_series', $res['similar']['results']), 0, 6) : [],
    ];
}

/**
 * Get Season Episodes List
 */
function tmdb_get_season_episodes($seriesId, $seasonNumber = 1, $lang = 'ar') {
    $res = tmdb_request("/tv/{$seriesId}/season/{$seasonNumber}", ['language' => $lang]);
    if (!$res || empty($res['episodes'])) return [];

    $episodes = [];
    foreach ($res['episodes'] as $ep) {
        $episodes[] = [
            'id' => $ep['id'],
            'episode_number' => $ep['episode_number'],
            'season_number' => $ep['season_number'],
            'name' => $ep['name'] ?: ('حلقة ' . $ep['episode_number']),
            'overview' => $ep['overview'] ?? '',
            'still' => !empty($ep['still_path']) ? TMDB_IMG_URL . $ep['still_path'] : '',
            'air_date' => $ep['air_date'] ?? '',
            'runtime' => $ep['runtime'] ?? 0,
            'rating' => round($ep['vote_average'] ?? 0, 1),
        ];
    }
    return $episodes;
}

/**
 * Search Movies and TV Shows
 */
function tmdb_search($query, $type = 'multi', $page = 1, $lang = 'ar') {
    $endpoint = ($type === 'movie') ? '/search/movie' : (($type === 'series' || $type === 'tv') ? '/search/tv' : '/search/multi');
    $res = tmdb_request($endpoint, ['query' => $query, 'page' => $page, 'language' => $lang]);
    if (!$res || empty($res['results'])) return [];

    $results = [];
    foreach ($res['results'] as $item) {
        $mediaType = $item['media_type'] ?? ($type === 'tv' ? 'series' : $type);
        if ($mediaType === 'movie') {
            $results[] = tmdb_format_movie($item);
        } elseif ($mediaType === 'tv' || $mediaType === 'series') {
            $results[] = tmdb_format_series($item);
        }
    }
    return $results;
}

/**
 * Get Genre List
 */
function tmdb_get_genres($type = 'movie', $lang = 'ar') {
    $endpoint = ($type === 'tv' || $type === 'series') ? '/genre/tv/list' : '/genre/movie/list';
    $res = tmdb_request($endpoint, ['language' => $lang]);
    return $res['genres'] ?? [];
}
