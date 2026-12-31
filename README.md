# Domino Score (النواة الأولى)
**لم تُترجم هذه الشيفرة ولم تُختبر بعد.**

## البنية
- `src/scoring.rs` الحساب والسجل واختباراته
- `src/db.rs` SQLite والترحيل
- `src/lib.rs` ربط الواجهة ومدخل Android
- `ui/app.slint` الشاشات

## التشغيل على الحاسوب
    cargo test
    cargo run

## مكتبات Android (يلزم SDK وNDK وJDK)
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
    cargo install cargo-ndk
    cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o jniLibs build --release --lib

## بناء APK عبر GitHub (دون تثبيت أدوات)
ارفع محتوى المجلد إلى مستودع، ثم افتح Actions وشغّل "APK". تجد `app-debug.apk` ضمن Artifacts.

## محلياً (Gradle 8.9 وJDK 17)
    cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o android/app/src/main/jniLibs build --release --lib
    gradle -p android assembleDebug

للإصدار الموقّع: عيّن `KEYSTORE` و`KEYSTORE_PASSWORD` و`KEY_ALIAS` و`KEY_PASSWORD` ثم `assembleRelease`.
