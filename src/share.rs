use jni::{objects::{JObject, JValue}, JavaVM};
use slint::android::AndroidApp;

/// يفتح نافذة المشاركة الأصلية.
pub fn share(app: &AndroidApp, text: &str) -> jni::errors::Result<()> {
    // المؤشران صالحان طوال عمر النشاط
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let class = env.find_class("android/content/Intent")?;
    let action = env.new_string("android.intent.action.SEND")?;
    let intent = env.new_object(&class, "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
    let mime = env.new_string("text/plain")?;
    env.call_method(&intent, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&mime)])?;
    let key = env.new_string("android.intent.extra.TEXT")?;
    let body = env.new_string(text)?;
    env.call_method(&intent, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&key), JValue::Object(&body)])?;
    let title = env.new_string("مشاركة النتيجة")?;
    let chooser = env.call_static_method(&class, "createChooser",
        "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
        &[JValue::Object(&intent), JValue::Object(&title)])?.l()?;
    env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&chooser)])?;
    Ok(())
}
