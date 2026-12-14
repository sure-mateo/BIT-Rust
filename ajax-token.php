<?php
require_once __DIR__ . '/config.php';
header('Content-Type: application/json');

$id = intval($_POST['id'] ?? 0);
$s = intval($_POST['s'] ?? 0);
$channel = getChannelById($id);
if (!$channel) {
    echo json_encode(['error' => 'Not found']);
    exit;
}
$max = getStreamCount($channel);
if ($s >= $max) $s = 0;
echo json_encode(['token' => generateToken($id, $s)]);
?>
