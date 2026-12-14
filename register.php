<?php
require_once __DIR__ . '/config.php';
redirectIfLoggedIn();
$error = handleRegister();
?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>إنشاء حساب - بت</title>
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
                <h1>إنشاء حساب جديد</h1>
                <p>انضم إلينا واستمتع بالمفضلة والقوائم</p>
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
                    <input type="password" name="password" required minlength="6" placeholder="أقل شيء 6 أحرف" autocomplete="new-password">
                </div>
                <button type="submit" class="auth-btn"><i class="fas fa-user-plus"></i> إنشاء الحساب</button>
            </form>
            <div class="auth-footer">
                لديك حساب بالفعل؟ <a href="login.php">تسجيل الدخول</a>
            </div>
            <a href="index.php" class="auth-back"><i class="fas fa-arrow-right"></i> العودة للرئيسية</a>
        </div>
    </div>
</body>
</html>
