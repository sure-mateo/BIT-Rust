<?php
require_once __DIR__ . '/config.php';
redirectIfLoggedIn();
$error = handleLogin();
?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>تسجيل الدخول - بت</title>
    <link rel="icon" type="image/png" href="assets/images/logo.png">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@300;400;600;700;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    <link rel="stylesheet" href="assets/css/style.css?v=5.1">
</head>
<body>
    <div class="auth-page">
        <div class="auth-card">
            <div class="auth-logo">
                <img src="assets/images/logo.png" alt="بت">
                <h1>تسجيل الدخول</h1>
                <p>مرحباً بعودتك</p>
            </div>
            <?php if ($error): ?>
            <div class="auth-error"><i class="fas fa-exclamation-circle"></i> <?= htmlspecialchars($error) ?></div>
            <?php endif; ?>
            <form method="post" class="auth-form">
                <div class="auth-field">
                    <label><i class="fas fa-envelope"></i> البريد الإلكتروني</label>
                    <input type="email" name="email" required placeholder="example@email.com" autocomplete="email">
                </div>
                <div class="auth-field">
                    <label><i class="fas fa-lock"></i> كلمة المرور</label>
                    <input type="password" name="password" required placeholder="كلمة المرور" autocomplete="current-password">
                </div>
                <button type="submit" class="auth-btn"><i class="fas fa-sign-in-alt"></i> دخول</button>
            </form>
            <div class="auth-footer">
                ما عندك حساب؟ <a href="register.php">إنشاء حساب</a>
            </div>
            <a href="index.php" class="auth-back"><i class="fas fa-arrow-right"></i> العودة للرئيسية</a>
        </div>
    </div>
</body>
</html>
