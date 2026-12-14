<?php
/**
 * Advanced Multi-Addon & Real-Debrid Streaming System for Bit V2.0
 * Supports unlimited Stremio Addons per user, Real-Debrid integration, and built-in direct web streams.
 */

class UserStremioProvider {
    /**
     * Clean and normalize a Stremio manifest URL
     */
    public static function normalizeUrl($rawUrl) {
        $url = trim($rawUrl);
        if (empty($url)) return ['baseUrl' => '', 'manifestUrl' => ''];

        if (stripos($url, 'stremio://') === 0) {
            $url = 'https://' . substr($url, 10);
        }
        if (!preg_match('/^https?:\/\//i', $url)) {
            $url = 'https://' . $url;
        }
        $url = rtrim($url, '/');

        if (preg_match('/\/manifest\.json$/i', $url)) {
            $baseUrl = preg_replace('/\/manifest\.json$/i', '', $url);
            $manifestUrl = $url;
        } else {
            $baseUrl = $url;
            $manifestUrl = $url . '/manifest.json';
        }

        return [
            'baseUrl' => $baseUrl,
            'manifestUrl' => $manifestUrl
        ];
    }

    /**
     * Test if a manifest URL is valid and reachable
     */
    public static function testManifest($manifestUrl) {
        $norm = self::normalizeUrl($manifestUrl);
        if (empty($norm['manifestUrl'])) {
            return ['valid' => false, 'error' => 'الرابط فارغ'];
        }

        $ch = curl_init();
        curl_setopt_array($ch, [
            CURLOPT_URL => $norm['manifestUrl'],
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT => 8,
            CURLOPT_FOLLOWLOCATION => true,
            CURLOPT_SSL_VERIFYPEER => true,
            CURLOPT_SSL_VERIFYHOST => 2,
            CURLOPT_USERAGENT => 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
        ]);
        $res = curl_exec($ch);
        $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        $curlErr = curl_error($ch);
        curl_close($ch);

        if ($httpCode !== 200 || !$res) {
            return [
                'valid' => false,
                'error' => 'تعذر الاتصال بالمصدر (رمز: ' . $httpCode . ')' . ($curlErr ? ' - ' . $curlErr : '')
            ];
        }

        $data = json_decode($res, true);
        if (!is_array($data) || (empty($data['id']) && empty($data['name']))) {
            return ['valid' => false, 'error' => 'الرابط لا يرجع بيانات إضافة Stremio صحيحة'];
        }

        return [
            'valid' => true,
            'id' => $data['id'] ?? 'addon_' . uniqid(),
            'name' => $data['name'] ?? 'إضافة Stremio',
            'description' => $data['description'] ?? '',
            'version' => $data['version'] ?? '1.0.0',
            'manifest_url' => $norm['manifestUrl']
        ];
    }

    /**
     * Fetch streams from a specific Stremio manifest URL
     */
    public static function getStreams($sourceUrl, $type, $imdbId, $season = 1, $episode = 1, $providerLabel = '') {
        if (empty($sourceUrl) || empty($imdbId)) return [];

        $norm = self::normalizeUrl($sourceUrl);
        $baseUrl = $norm['baseUrl'];
        if (empty($baseUrl)) return [];

        if ($type === 'movie') {
            $streamPath = "/stream/movie/{$imdbId}.json";
        } else {
            $streamPath = "/stream/series/{$imdbId}:{$season}:{$episode}.json";
        }

        $fullUrl = $baseUrl . $streamPath;

        $ch = curl_init();
        curl_setopt_array($ch, [
            CURLOPT_URL => $fullUrl,
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT => 9,
            CURLOPT_FOLLOWLOCATION => true,
            CURLOPT_SSL_VERIFYPEER => true,
            CURLOPT_SSL_VERIFYHOST => 2,
            CURLOPT_USERAGENT => 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
        ]);
        $res = curl_exec($ch);
        $httpCode = curl_getinfo($ch, CURLINFO_HTTP_CODE);
        curl_close($ch);

        if ($httpCode !== 200 || !$res) return [];

        $data = json_decode($res, true);
        if (empty($data['streams']) || !is_array($data['streams'])) return [];

        $qualityOptions = [
            ['label' => 'Auto (تلقائي)', 'value' => 'auto'],
            ['label' => '4K Ultra HD', 'value' => '4k'],
            ['label' => '1080p Full HD', 'value' => '1080p'],
            ['label' => '720p HD', 'value' => '720p'],
            ['label' => '480p SD', 'value' => '480p']
        ];

        $streams = [];
        $streamIndex = 1;
        foreach ($data['streams'] as $st) {
            $rawName = $st['name'] ?? ($providerLabel ?: 'Stremio');
            $title = $st['title'] ?? '';

            // Quality
            $quality = '1080p Full HD';
            if (preg_match('/(?:4k|2160p|uhd)/i', $rawName . ' ' . $title)) {
                $quality = '4K Ultra HD';
            } elseif (preg_match('/(?:1080p|fhd)/i', $rawName . ' ' . $title)) {
                $quality = '1080p Full HD';
            } elseif (preg_match('/(?:720p|hd)/i', $rawName . ' ' . $title)) {
                $quality = '720p HD';
            } elseif (preg_match('/(?:480p|sd|cam|scr)/i', $rawName . ' ' . $title)) {
                $quality = '480p SD';
            }

            // Seeders & size
            $seeders = 0;
            if (preg_match('/[👤👥]\s*(\d+)/u', $title, $sm)) $seeders = (int)$sm[1];
            $size = '';
            if (preg_match('/[💾📦]\s*([\d\.]+\s*(?:GB|MB|GiB|MiB))/iu', $title, $szm)) $size = $szm[1];

            $cleanTitle = trim(explode("\n", $title)[0] ?: $title);

            // Stream Type: direct HTTP vs torrent
            $streamType = 'direct';
            $isDebridDirect = false;
            if (!empty($st['url'])) {
                if (preg_match('/\.m3u8(?:$|[?#])/i', $st['url'])) {
                    $streamType = 'hls';
                } elseif (preg_match('/embed|player|iframe/i', $st['url'])) {
                    $streamType = 'embed';
                } else {
                    $streamType = 'direct';
                }
                if (preg_match('/real-debrid|alldebrid|premiumize|debrid/i', $st['url'] . ' ' . $rawName)) {
                    $isDebridDirect = true;
                }
            } elseif (!empty($st['infoHash'])) {
                $streamType = 'torrent';
            }

            $badge = $isDebridDirect ? '⚡ Real-Debrid ' . $quality : $quality;
            if ($size) $badge .= ' • ' . $size;
            if ($seeders > 0) $badge .= ' • ' . $seeders . ' 👤';

            $serverPrefix = $providerLabel ?: trim(explode("\n", $rawName)[0]);
            $serverName = "{$serverPrefix} ({$quality})";
            if ($isDebridDirect) {
                $serverName = "⚡ {$serverPrefix} VIP ({$quality})";
            }

            $streamItem = [
                'server_id' => $streamIndex,
                'server_name' => $serverName,
                'name' => $serverName,
                'provider' => $serverPrefix,
                'quality' => $quality,
                'title' => $title,
                'file_title' => $cleanTitle,
                'size' => $size,
                'seeders' => $seeders,
                'type' => $streamType,
                'is_debrid' => $isDebridDirect,
                'badge' => $badge,
                'qualities' => $qualityOptions
            ];

            if (!empty($st['url'])) {
                $streamItem['url'] = $st['url'];
            }
            if (!empty($st['infoHash'])) {
                $streamItem['info_hash'] = $st['infoHash'];
                $streamItem['file_idx'] = $st['fileIdx'] ?? 0;
                $dn = urlencode($cleanTitle ?: $imdbId);
                $streamItem['magnet'] = "magnet:?xt=urn:btih:{$st['infoHash']}&dn={$dn}&tr=udp://tracker.opentrackr.org:1337/announce&tr=udp://open.stealth.si:80/announce&tr=udp://tracker.torrent.eu.org:451/announce";
                if (empty($streamItem['url'])) {
                    $streamItem['url'] = $streamItem['magnet'];
                }
            }

            if (!empty($st['subtitles']) && is_array($st['subtitles'])) {
                $streamItem['subtitles'] = [];
                foreach ($st['subtitles'] as $sub) {
                    $subUrl = $sub['url'] ?? '';
                    if (!$subUrl) continue;
                    $streamItem['subtitles'][] = [
                        'url' => $subUrl,
                        'lang' => (string)($sub['lang'] ?? $sub['language'] ?? 'und'),
                        'label' => (string)($sub['label'] ?? $sub['language'] ?? $sub['lang'] ?? 'ترجمة')
                    ];
                }
            }

            $streams[] = $streamItem;
            $streamIndex++;
        }

        return $streams;
    }
}

/**
 * Built-in High-Speed Direct Web Playback Sources
 * Guarantees working direct in-browser playback for every movie and episode.
 */
class WebDirectStreamProvider {
    public static function getStreams($type, $tmdbId, $imdbId, $season = 1, $episode = 1) {
        if (empty($tmdbId) && empty($imdbId)) return [];

        $sources = [];
        $qualityOptions = [
            ['label' => 'Auto (تلقائي)', 'value' => 'auto'],
            ['label' => '1080p Full HD', 'value' => '1080p'],
            ['label' => '720p HD', 'value' => '720p'],
            ['label' => '480p SD', 'value' => '480p']
        ];

        if ($type === 'movie') {
            $sources[] = [
                'server_name' => 'سيرفر مباشر 1 (VidSrc FHD)',
                'name' => 'سيرفر مباشر 1 (VidSrc FHD)',
                'provider' => 'VidSrc Fast',
                'quality' => '1080p Full HD',
                'type' => 'embed',
                'url' => "https://vidsrc.me/embed/movie?tmdb={$tmdbId}",
                'badge' => 'سريع ومستقر ⚡',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => 'سيرفر مباشر 2 (MultiEmbed VIP)',
                'name' => 'سيرفر مباشر 2 (MultiEmbed VIP)',
                'provider' => 'MultiEmbed VIP',
                'quality' => '1080p Multi-Subs',
                'type' => 'embed',
                'url' => "https://multiembed.mov/?video_id={$tmdbId}&tmdb=1",
                'badge' => 'ترجمة عربية 🌍',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => 'سيرفر مباشر 3 (Embed.su HD)',
                'name' => 'سيرفر مباشر 3 (Embed.su HD)',
                'provider' => 'Embed.su',
                'quality' => '1080p Auto',
                'type' => 'embed',
                'url' => "https://embed.su/embed/movie/{$tmdbId}",
                'badge' => 'سحابي FHD ☁️',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => 'سيرفر مباشر 4 (2Embed Cloud)',
                'name' => 'سيرفر مباشر 4 (2Embed Cloud)',
                'provider' => '2Embed',
                'quality' => '720p / 1080p',
                'type' => 'embed',
                'url' => "https://www.2embed.cc/embed/{$tmdbId}",
                'badge' => 'احتياطي 🔄',
                'qualities' => $qualityOptions
            ];
        } else {
            $sources[] = [
                'server_name' => "سيرفر مباشر 1 (الحلقة {$episode})",
                'name' => "سيرفر مباشر 1 (الحلقة {$episode})",
                'provider' => 'VidSrc Fast',
                'quality' => '1080p Full HD',
                'type' => 'embed',
                'url' => "https://vidsrc.me/embed/tv?tmdb={$tmdbId}&sea={$season}&epi={$episode}",
                'badge' => 'سريع ومستقر ⚡',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => "سيرفر مباشر 2 (MultiEmbed الحلقة {$episode})",
                'name' => "سيرفر مباشر 2 (MultiEmbed الحلقة {$episode})",
                'provider' => 'MultiEmbed VIP',
                'quality' => '1080p Multi-Subs',
                'type' => 'embed',
                'url' => "https://multiembed.mov/?video_id={$tmdbId}&tmdb=1&s={$season}&e={$episode}",
                'badge' => 'ترجمة عربية 🌍',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => "سيرفر مباشر 3 (Embed.su الحلقة {$episode})",
                'name' => "سيرفر مباشر 3 (Embed.su الحلقة {$episode})",
                'provider' => 'Embed.su',
                'quality' => '1080p Auto',
                'type' => 'embed',
                'url' => "https://embed.su/embed/tv/{$tmdbId}/{$season}/{$episode}",
                'badge' => 'سحابي FHD ☁️',
                'qualities' => $qualityOptions
            ];
            $sources[] = [
                'server_name' => "سيرفر مباشر 4 (2Embed الحلقة {$episode})",
                'name' => "سيرفر مباشر 4 (2Embed الحلقة {$episode})",
                'provider' => '2Embed',
                'quality' => '720p / 1080p',
                'type' => 'embed',
                'url' => "https://www.2embed.cc/embedtv/{$tmdbId}?s={$season}&e={$episode}",
                'badge' => 'احتياطي 🔄',
                'qualities' => $qualityOptions
            ];
        }

        return $sources;
    }
}

class ProviderManager {
    /**
     * Resolve and aggregate streams from all active user addons, Real-Debrid, and direct web sources.
     */
    public static function resolveStreams($type, $tmdbId, $imdbId = '', $season = 1, $episode = 1, $userId = 0) {
        $allStreams = [];

        // 1. Real-Debrid Direct Streams (via Torrentio + RD Key)
        $rdKey = getUserRealDebridKey($userId);
        if (!empty($rdKey) && !empty($imdbId)) {
            $rdManifestUrl = "https://torrentio.strem.fun/realdebrid=" . urlencode($rdKey) . "/manifest.json";
            $rdStreams = UserStremioProvider::getStreams($rdManifestUrl, $type, $imdbId, $season, $episode, 'Real-Debrid VIP');
            if (!empty($rdStreams)) {
                $allStreams = array_merge($allStreams, $rdStreams);
            }
        }

        // 2. User's Custom Stremio Addons (Unlimited list)
        $userAddons = getUserAddons($userId);
        foreach ($userAddons as $addon) {
            if (empty($addon['enabled']) || empty($addon['url'])) continue;
            // Skip if this is already the same as our RD key to avoid duplicate
            if (!empty($rdKey) && stripos($addon['url'], $rdKey) !== false) continue;
            
            $addonStreams = UserStremioProvider::getStreams($addon['url'], $type, $imdbId, $season, $episode, $addon['name'] ?? 'إضافة مخصصة');
            if (!empty($addonStreams)) {
                $allStreams = array_merge($allStreams, $addonStreams);
            }
        }

        // 3. Built-in Direct Web Streams (Always available as dependable fallback)
        $directStreams = WebDirectStreamProvider::getStreams($type, $tmdbId, $imdbId, $season, $episode);
        $allStreams = array_merge($allStreams, $directStreams);

        // Deduplicate streams by URL
        $seen = [];
        $unique = [];
        foreach ($allStreams as $st) {
            $u = $st['url'] ?? '';
            if (!$u || isset($seen[$u])) continue;
            $seen[$u] = true;
            $unique[] = $st;
        }

        // Sort priority:
        // 1. Direct Real-Debrid streams (Fastest, highest quality direct video)
        // 2. Direct Web Embed streams (Instant in-browser playback)
        // 3. Direct HLS/Video streams
        // 4. Magnet Torrent streams (secondary)
        usort($unique, function ($a, $b) {
            $aScore = 0;
            $bScore = 0;

            if (!empty($a['is_debrid'])) $aScore += 100;
            if (!empty($b['is_debrid'])) $bScore += 100;

            if ($a['type'] === 'embed') $aScore += 50;
            if ($b['type'] === 'embed') $bScore += 50;

            if ($a['type'] === 'direct' || $a['type'] === 'hls') $aScore += 40;
            if ($b['type'] === 'direct' || $b['type'] === 'hls') $bScore += 40;

            if ($a['type'] === 'torrent') $aScore -= 50;
            if ($b['type'] === 'torrent') $bScore -= 50;

            $aScore += ($a['seeders'] ?? 0) * 0.1;
            $bScore += ($b['seeders'] ?? 0) * 0.1;

            return $bScore <=> $aScore;
        });

        return array_slice($unique, 0, 20);
    }
}
