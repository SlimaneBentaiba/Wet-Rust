//! Android entry point: styled black shell page with the Wet splash logo,
//! then the mobile WebView app.

use dioxus::prelude::*;

// Android shell page. It already contains the CSS, the fonts and the Wet
// logo, so the first frame is styled and the logo stays on screen (in the
// same place as the native launch screen) until the app has drawn.
const ANDROID_INDEX: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover">
<meta name="theme-color" content="#000000">
<meta name="color-scheme" content="dark">
<title>Wet</title>
<style>html,body{background:#000;color:#fff;margin:0;padding:0;min-height:100%;color-scheme:dark}#main{background:#000;min-height:100vh}
#boot{position:fixed;left:0;top:0;right:0;bottom:0;z-index:99999;background:#000;display:flex;align-items:center;justify-content:center}
#boot img{width:240px;height:240px}</style>
<style>__FONTS__</style>
<style>__CSS__</style>
</head>
<body>
<div id="main"></div>
<div id="boot"><img alt="" src="__LOGO__"></div>
<script>
(function(){
var main=document.getElementById('main'),boot=document.getElementById('boot'),done=false,n=0;
function told(){
  if(window.WetNative){try{window.WetNative.ready();}catch(e){}return;}
  if(++n<25)setTimeout(told,200);
}
function finish(){
  if(done)return;done=true;
  if(boot&&boot.parentNode)boot.parentNode.removeChild(boot);
  told();
}
function soon(){
  requestAnimationFrame(function(){requestAnimationFrame(finish);});
  setTimeout(finish,500);
}
if(main.firstChild){soon();}
else{
  var mo=new MutationObserver(function(){if(main.firstChild){mo.disconnect();soon();}});
  mo.observe(main,{childList:true});
}
setTimeout(finish,6000);
})();
</script>
</body>
</html>
"##;

fn android_index() -> String {
    ANDROID_INDEX
        .replace("__FONTS__", &crate::font_css())
        .replace("__CSS__", include_str!("../../assets/main.css"))
        .replace("__LOGO__", include_str!("../../assets/android/splash_logo.b64").trim())
}

pub fn launch(app: fn() -> Element) {
    let cfg = dioxus::mobile::Config::new()
        .with_custom_index(android_index())
        .with_background_color((0, 0, 0, 255));
    dioxus::LaunchBuilder::mobile().with_cfg(cfg).launch(app);
}
