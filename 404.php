<?php http_response_code(404); ?>
<!DOCTYPE html>
<html lang="ar" dir="rtl">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>404 - غير موجود</title>
    <link href="https://fonts.googleapis.com/css2?family=Cairo:wght@300;400;600;700;900&display=swap" rel="stylesheet">
    <link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css">
    <link rel="stylesheet" href="assets/css/style.css?v=1.0">
    <style>
    .error-page { display:flex; align-items:center; justify-content:center; min-height:100vh; text-align:center; }
    .error-page h1 { font-size:6rem; color:var(--primary); margin:0; }
    .error-page p { color:var(--text-secondary); margin:20px 0; }
    </style>
</head>
<body>
    <div class="error-page">
        <div>
            <h1>404</h1>
            <p>عذراً، الصفحة التي تبحث عنها غير موجودة</p>
            <a href="index.php" class="btn btn-primary"><i class="fas fa-home"></i> العودة للرئيسية</a>
        </div>
    </div>
</body>
</html>
