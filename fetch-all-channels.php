<?php
/**
 * Fetch ALL channels from iptv-org master playlist (~40k+ channels)
 * Visit this page in your browser to run it.
 * 
 * After completion, channels-data.php will be rebuilt with:
 *  - ALL channels (sports, news, kids, movies, series, documentary, religious, educational, entertainment, general)
 *  - Arabic channels FIRST
 *  - Music channels removed
 *  - Deduplicated (by tvg-id, best quality URL kept)
 *  - Multiple backup URLs retained
 * 
 * WARNING: This may take 30-60 seconds on slow hosting.
 */

set_time_limit(300);
$isWeb = php_sapi_name() !== 'cli';

function out($msg) {
    global $isWeb;
    echo $msg . ($isWeb ? "<br>\n" : "\n");
    flush();
    if ($isWeb && ob_get_level()) ob_flush();
}

$MASTER_URL = 'https://iptv-org.github.io/iptv/index.m3u';
$OUTPUT_FILE = __DIR__ . '/channels-data.php';

if ($isWeb) {
    echo "<!DOCTYPE html><html dir='ltr'><head><meta charset='utf-8'><title>جلب كل القنوات</title>";
    echo "<style>body{background:#111;color:#0f0;font:14px monospace;padding:20px;max-width:800px;margin:auto}</style></head><body>";
    echo "<h2 style='color:#00bfff'>⏳ جاري تحميل كل قنوات iptv-org ...</h2>";
    echo "<div id='log'>";
}

out("Downloading master playlist from iptv-org...");

$m3u = @file_get_contents($MASTER_URL);
if (!$m3u) {
    $ch = curl_init();
    curl_setopt_array($ch, [
        CURLOPT_URL => $MASTER_URL,
        CURLOPT_RETURNTRANSFER => true,
        CURLOPT_FOLLOWLOCATION => true,
        CURLOPT_SSL_VERIFYPEER => true,
        CURLOPT_SSL_VERIFYHOST => 2,
        CURLOPT_TIMEOUT => 120,
        CURLOPT_USERAGENT => 'Mozilla/5.0',
    ]);
    $m3u = curl_exec($ch);
    curl_close($ch);
}
if (!$m3u) { out("❌ FAILED to download master playlist"); exit; }

out("✓ Downloaded " . number_format(strlen($m3u)) . " bytes");

$lines = explode("\n", $m3u);
$totalLines = count($lines);
out("✓ Parsing {$totalLines} lines...");

// Parse m3u
$entries = [];
$i = 0;
while ($i < $totalLines) {
    $line = trim($lines[$i]);
    $i++;
    if (empty($line) || strpos($line, '#EXTM3U') === 0) continue;
    if (strpos($line, '#EXTINF:') !== 0) continue;

    // Parse EXTINF
    $tvg_id = ''; $tvg_logo = ''; $group_title = ''; $name = '';
    $quality = ''; $user_agent = ''; $referer = '';

    if (preg_match('/tvg-id="([^"]*)"/', $line, $m)) $tvg_id = $m[1];
    if (preg_match('/tvg-logo="([^"]*)"/', $line, $m)) $tvg_logo = $m[1];
    if (preg_match('/group-title="([^"]*)"/', $line, $m)) $group_title = $m[1];
    if (preg_match('/http-referrer="([^"]*)"/', $line, $m)) $referer = $m[1];
    if (preg_match('/http-user-agent="([^"]*)"/', $line, $m)) $user_agent = $m[1];

    $commaPos = strrpos($line, ',');
    if ($commaPos === false) continue;
    $name = trim(substr($line, $commaPos + 1));

    if (empty($name)) continue;

    // Extract quality
    if (preg_match('/\((\d+p)\)/i', $name, $m)) {
        $quality = $m[1];
        $name = trim(preg_replace('/\(\d+p\)/i', '', $name));
    }
    $name = trim(preg_replace('/\[.*?\]/', '', $name));
    $name = trim(preg_replace('/\s+/', ' ', $name));
    if (empty($name)) continue;

    // Get URL(s) after EXTINF
    $urls = [];
    $uaOverride = $user_agent;
    $refOverride = $referer;

    while ($i < $totalLines) {
        $nextLine = trim($lines[$i]);
        if (empty($nextLine)) { $i++; continue; }
        if (strpos($nextLine, '#EXTINF:') === 0) break;
        if (strpos($nextLine, '#EXTVLCOPT:http-referrer=') === 0) {
            $refOverride = substr($nextLine, strpos($nextLine, '=') + 1);
            $i++; continue;
        }
        if (strpos($nextLine, '#EXTVLCOPT:http-user-agent=') === 0) {
            $uaOverride = substr($nextLine, strpos($nextLine, '=') + 1);
            $i++; continue;
        }
        if (strpos($nextLine, '#') === 0 || strpos($nextLine, '#EXTVLCOPT:') === 0) { $i++; continue; }
        if (preg_match('#^https?://#i', $nextLine)) {
            $urls[] = $nextLine;
            $i++; break;
        }
        $i++;
    }
    if (empty($urls)) continue;

    $entries[] = [
        'tvg_id' => $tvg_id, 'name' => $name, 'tvg_logo' => $tvg_logo,
        'group_title' => $group_title, 'url' => $urls[0],
        'quality' => $quality, 'user_agent' => $uaOverride, 'referer' => $refOverride,
    ];
}

$rawCount = count($entries);
out("✓ Parsed {$rawCount} raw entries");

// Deduplicate
out("Deduplicating...");
$channelMap = [];
foreach ($entries as $e) {
    $key = !empty($e['tvg_id']) ? $e['tvg_id'] : 'name:' . mb_strtolower(trim($e['name']));
    if (!isset($channelMap[$key])) {
        $channelMap[$key] = ['entry' => $e, 'urls' => [$e['url']]];
    } else {
        if (!in_array($e['url'], $channelMap[$key]['urls'])) {
            if (!empty($e['quality']) && !empty($channelMap[$key]['entry']['quality'])) {
                $q2 = intval($e['quality']);
                $q1 = intval($channelMap[$key]['entry']['quality']);
                if ($q2 > $q1) {
                    array_unshift($channelMap[$key]['urls'], $e['url']);
                    $channelMap[$key]['entry'] = $e;
                } else {
                    $channelMap[$key]['urls'][] = $e['url'];
                }
            } else {
                $channelMap[$key]['urls'][] = $e['url'];
            }
        }
    }
}

$uniqueCount = count($channelMap);
out("✓ {$uniqueCount} unique channels after dedup");

// Classify
function classifyChannel($name, $groupTitle) {
    $n = mb_strtolower($name, 'UTF-8');

    // Music filter
    if (preg_match('/music|موسيقى|mtv|أغاني|concert|melody|طرب|radio.?visione|tunebox|viva.?latino|70-80|4.?fun|4ever|9x.?jalwa|9x.?jhakaas|9x.?tashan|9xm|8xm|aaryaa|dance|dj|hit.?music|mashup|song|trash|video.?hits|vchannel|pearl.?fm|club.?music|musica|musique|88.?stereo|radio.?tv/i', $n)) return 'music';
    // Sports
    if (preg_match('/رياض|sport|espn|bein|كأس|دوري|football|tennis|basketball|nfl|nba|ufc|wwe|mlb|nhl|f1|boxing|cricket|golf|olympic|stadium|fight|racing|moto|كرة|stade|ncaa/i', $n)) return 'sports';
    // News
    if (preg_match('/اخبار|أخبار|news|cnn|bbc|aljazeera|الجزيرة|العربية|france24|euronews|ntv|russia.?today|press.?tv|bloomberg|cnbc|reuters|alhurra|الحرة|الحدث|سكاي|عرب|sky.?news|aaj.?tak|aaj.?news|92.?news|abc.?news|cbs.?news|fox.?news|nbc.?news|pbs.?news|msnbc|24.?kz|60.?minutes/i', $n)) return 'news';
    // Kids
    if (preg_match('/أطفال|kids|كرتون|children|disney|cartoon|nickelodeon|طفل|spacetoon|baby|toddler|junior|boomerang|majid|مجيد|treehouse|pbs.?kids/i', $n)) return 'kids';
    // Movies
    if (preg_match('/movie|سينما|أفلام|film|hbo|paramount|cinema|action|horror|thriller|star.?movies|&flix|&pictures|&tv|&xplor|312.?kino|cinemax|showtime|hitz/i', $n)) return 'movies';
    // Series
    if (preg_match('/مسلسل|series|drama|دراما|syria|sitcom|episode|48.?hours|crime|investigation|teleseries/i', $n)) return 'series';
    // Documentary
    if (preg_match('/documentary|وثائقي|nat.*geo|discovery|history|nature|science/i', $n)) return 'documentary';
    // Religious
    if (preg_match('/دين|religious|islam|قرآن|مسجد|quran|church|islamic|masjid|aastha|aadinath|abalfadhl|adventist|bible|christ|faith|god|gospel|praise|sermon|spiritual|tbn|3abn|ministries/i', $n)) return 'religious';
    // Educational
    if (preg_match('/تعليم|school|university|learning|education|course|academy/i', $n)) return 'educational';
    // Entertainment
    if (preg_match('/ترفيه|entertainment|rotana|روتانا|lbc|comedy|tlc|bravo|usa.?network|syfy|amc|food|cooking|travel|game.?show|reality|variety|showtime|starz|fun.?tv|comic|e!\b|vh1|tru/i', $n)) return 'entertainment';

    // group-title fallback
    $g = mb_strtolower($groupTitle, 'UTF-8');
    if (!empty($g)) {
        if (strpos($g, 'music') !== false) return 'music';
        if (strpos($g, 'sport') !== false) return 'sports';
        if (strpos($g, 'news') !== false) return 'news';
        if (strpos($g, 'kids') !== false) return 'kids';
        if (strpos($g, 'movie') !== false) return 'movies';
        if (strpos($g, 'documentary') !== false) return 'documentary';
        if (strpos($g, 'religious') !== false) return 'religious';
        if (strpos($g, 'education') !== false) return 'educational';
        if (strpos($g, 'entertain') !== false) return 'entertainment';
    }
    return 'general';
}

function isArabic($name) {
    // Arabic Unicode script
    if (preg_match('/\p{Arabic}/u', $name)) return true;

    $n = strtolower($name);

    // Arabic countries & region names
    if (preg_match('/\b(algeria|egypt|saudi|arabia|qatar|uae|emirates|dubai|abu.?dhabi|sharjah|ajman|kuwait|oman|bahrain|iraq|jordan|lebanon|syria|yemen|libya|sudan|morocco|tunisia|palestine|somalia|mauritania|djibouti|comoros|arab)\b/i', $n)) return true;

    // Arabic channel networks & known brands
    if (preg_match('/\b(al.?jazeera|al.?arabiya|mbc|rotana|osc|be.?in|al.?hurra|al.?mayadeen|al.?ghad|sky.?news.?arabia|france.?24.?arab|i24|trt.?arab|dw.?arab|alarab|alrai|rum.?online|ur.?rouba|add.?tv|al.?sharq|watan|al.?hadath|al.?qarra|al.?majd|al.?resala|al.?nas|al.?khalij|al.?thaqafiya|al.?iraqiya|al.?sumaria|al.?furat|al.?sharqiya|al.?falluja|al.?anbar|al.?taghier|al.?kawthar|al.?fayhaa|al.?salam|al.?noor|al.?eman|al.?iman|al.?zahra|al.?television|syria.?tv|dubai.?tv|abu.?dhabi|ajman.?tv|sharjah.?tv|ras.?al.?khaimah|al.?ain|al.?dhafra)\b/i', $n)) return true;

    // Cities & regions known as Arabic
    if (preg_match('/\b(cairo|baghdad|damascus|beirut|amman|riyadh|doha|muscat|manama|kuwait.?city|jeddah|mecca|medina|tripoli|alexandria|casa.?blanca|rabat|tunis|algiers|khartoum|sana|gaza|ramallah|najaf|karbala|basra|mosul|erbil|sulaymaniyah)\b/i', $n)) return true;

    return false;
}

out("Classifying...");
$classCount = [];
$arabicChannels = [];
$otherChannels = [];
$musicCount = 0;

foreach ($channelMap as $key => $data) {
    $e = $data['entry'];
    $cat = classifyChannel($e['name'], $e['group_title']);
    if ($cat === 'music') { $musicCount++; continue; }

    if (!isset($classCount[$cat])) $classCount[$cat] = 0;
    $classCount[$cat]++;

    $ch = ['id' => 0, 'name' => $e['name'], 'stream_url' => $e['url']];
    if (!empty($e['tvg_logo'])) $ch['cover_image'] = $e['tvg_logo'];
    else $ch['cover_image'] = '';
    if (count($data['urls']) > 1) $ch['stream_urls'] = $data['urls'];
    $ch['category'] = $cat;
    if (!empty($e['tvg_id'])) $ch['tvg_id'] = $e['tvg_id'];

    if (isArabic($e['name'])) $arabicChannels[] = $ch;
    else $otherChannels[] = $ch;
}

$allChannels = array_merge($arabicChannels, $otherChannels);
$id = 1;
foreach ($allChannels as &$ch) { $ch['id'] = $id++; }
unset($ch);

out("=== RESULTS ===");
out("Total channels: " . count($allChannels));
out("Arabic channels: " . count($arabicChannels));
out("Non-Arabic: " . count($otherChannels));
out("Music removed: {$musicCount}");
out("");
out("Category distribution:");
foreach ($classCount as $cat => $cnt) {
    out("  {$cat}: {$cnt}");
}

// Write file
out("");
out("Writing channels-data.php...");
$fh = fopen($OUTPUT_FILE, 'w');
if (!$fh) { out("❌ Cannot write file - check permissions"); exit; }

fwrite($fh, "<?php\nreturn [\n");
foreach ($allChannels as $ch) {
    $hasMultiple = isset($ch['stream_urls']);
    fwrite($fh, "    [\n");
    fwrite($fh, "        'id' => {$ch['id']},\n");
    fwrite($fh, "        'name' => " . var_export($ch['name'], true) . ",\n");

    if ($hasMultiple) {
        fwrite($fh, "        'stream_urls' => [\n");
        foreach ($ch['stream_urls'] as $u) fwrite($fh, "            " . var_export($u, true) . ",\n");
        fwrite($fh, "        ],\n");
    } else {
        fwrite($fh, "        'stream_url' => " . var_export($ch['stream_url'], true) . ",\n");
    }

    if (!empty($ch['cover_image'])) fwrite($fh, "        'cover_image' => " . var_export($ch['cover_image'], true) . ",\n");
    fwrite($fh, "        'category' => " . var_export($ch['category'], true) . ",\n");
    if (!empty($ch['tvg_id'])) fwrite($fh, "        'tvg_id' => " . var_export($ch['tvg_id'], true) . ",\n");
    fwrite($fh, "    ],\n");
}
fwrite($fh, "];\n");
fclose($fh);

$size = number_format(filesize($OUTPUT_FILE));
out("✓ Done! File size: {$size} bytes");

if ($isWeb) {
    echo "</div><p style='color:#00bfff;font-size:18px;margin-top:30px'>✅ تم بنجاح! تمت إضافة <strong>" . count($allChannels) . "</strong> قناة</p>";
    echo "<p>↓ يمكنك الآن الذهاب إلى <a href='index.php' style='color:#0f0'>الصفحة الرئيسية</a></p>";
    echo "</body></html>";
}
