//! Arayüzün görünüşü: eski index.html'deki CSS ve sayfa yapısı, karakteri karakterine aynı.
//! Görünüş bu iki sabitten gelir; davranışın tamamı lib.rs'de Rust ile yazılı.

pub const CSS: &str = r####"
  :root{--bg:#f3f3f3;--panel:#fff;--bar:#e6e6e6;--line:#c9c9c9;--text:#222;--muted:#777;--accent:#f08c00;--soft:#fff7ec;--ok:#2e8b3d;--err:#c0392b;--btn1:#fff;--btn2:#ececec}
  .dark{--bg:#1e1f22;--panel:#2b2d31;--bar:#25262a;--line:#3d3f45;--text:#e8e8e8;--muted:#9a9ca3;--soft:#3a2f20;--btn1:#3a3c42;--btn2:#323438;--ok:#5cc46e;--err:#ef6b5b}
  *{box-sizing:border-box;margin:0}
  html,body{height:100%}
  body{font:14px "Segoe UI",system-ui,sans-serif;color:var(--text);background:var(--bg);display:flex;flex-direction:column;user-select:none;overflow:hidden}
  button{font:inherit;color:inherit;cursor:pointer}
  .menu{background:var(--bar);border-bottom:1px solid var(--line);padding:4px 8px;display:flex;gap:2px;align-items:center}
  .menu button{background:none;border:none;padding:4px 10px;border-radius:3px}
  .menu button:hover{background:var(--line)}
  .menu .sp{flex:1}
  #update{display:none;background:var(--accent);color:#fff;padding:6px 12px;font-size:13px;cursor:pointer}
  main{flex:1;display:flex;flex-direction:column;padding:14px;gap:12px;min-height:0}
  #drop{flex:1;border:2px dashed var(--line);border-radius:6px;background:var(--panel);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;cursor:pointer;transition:.15s;min-height:150px;padding:10px;text-align:center;overflow:hidden}
  #drop.over{border-color:var(--accent);background:var(--soft)}
  .logo{width:72px;height:72px;border-radius:16px;background:var(--accent);color:#fff;font-size:44px;line-height:72px;text-align:center;font-weight:700}
  #thumb{max-width:160px;max-height:120px;border-radius:6px;display:none;box-shadow:0 2px 8px #0003}
  #fname{font-size:16px;font-weight:600;word-break:break-all;margin-top:6px}
  #hint{color:var(--muted)}
  #list{font-size:12px;color:var(--muted);max-height:60px;overflow:auto;width:100%}
  #formats{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;max-height:140px;overflow:auto}
  #formats button{border:1px solid var(--line);background:linear-gradient(var(--btn1),var(--btn2));padding:8px 14px;border-radius:4px;min-width:72px;position:relative}
  #formats button:hover{border-color:var(--accent);background:var(--soft)}
  #formats button:disabled{opacity:.5;cursor:wait}
  #formats sup{position:absolute;top:2px;left:4px;font-size:9px;color:var(--muted)}
  .prog{display:none;align-items:center;gap:10px}
  .busy .prog{display:flex}
  .track{flex:1;height:8px;background:var(--line);border-radius:4px;overflow:hidden}
  #fill{height:100%;width:0;background:var(--accent);transition:width .2s}
  #pct{min-width:120px;font-size:12px;color:var(--muted);text-align:right}
  .prog button{border:1px solid var(--line);background:var(--panel);padding:3px 10px;border-radius:4px}
  .status{background:var(--bar);border-top:1px solid var(--line);padding:6px 12px;font-size:12px;color:var(--muted);display:flex;gap:10px;align-items:center;min-height:30px}
  .status span{flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .status.ok span{color:var(--ok)} .status.err span{color:var(--err);white-space:normal}
  .status button{border:1px solid var(--line);background:var(--panel);padding:2px 10px;border-radius:4px;display:none;white-space:nowrap}
  .panel{position:fixed;inset:0;background:#0006;display:none;align-items:center;justify-content:center;z-index:9}
  .panel.open{display:flex}
  .box{background:var(--panel);border:1px solid var(--line);border-radius:8px;padding:18px;width:min(420px,92vw);max-height:90vh;overflow:auto;display:flex;flex-direction:column;gap:12px}
  .box h3{font-size:15px}
  .row{display:flex;align-items:center;gap:10px;justify-content:space-between}
  .row label{flex:1}
  .row input[type=number]{width:90px;padding:4px;background:var(--bg);color:var(--text);border:1px solid var(--line);border-radius:4px}
  .row input[type=range]{flex:1}
  .box .act{border:1px solid var(--line);background:linear-gradient(var(--btn1),var(--btn2));padding:6px 12px;border-radius:4px}
  .muted{color:var(--muted);font-size:12px}
  .eng{display:flex;justify-content:space-between;align-items:center;padding:6px 0;border-bottom:1px solid var(--line)}
"####;

pub const BODY: &str = r####"
<div class="menu">
  <button id="openFile" data-t="file"></button>
  <button id="openDir" data-t="folder"></button>
  <button id="setBtn" data-t="settings"></button>
  <button id="engBtn" data-t="engines"></button>
  <button id="ctx" data-t="ctx"></button>
  <span class="sp"></span>
  <button id="theme" title="Tema / Theme">🌓</button>
  <button id="lang">EN</button>
  <button id="about" data-t="about"></button>
</div>
<div id="update"></div>
<main>
  <div id="drop">
    <div class="logo" id="logo">⇄</div>
    <img id="thumb" alt="">
    <div id="fname"></div>
    <div id="hint"></div>
    <div id="list"></div>
  </div>
  <div id="formats"></div>
  <div class="prog"><div class="track"><div id="fill"></div></div><div id="pct"></div><button id="stop" data-t="cancel"></button></div>
</main>
<div class="status" id="statusBar"><span id="status"></span><button id="reveal" data-t="reveal"></button><button id="link"></button></div>

<div class="panel" id="setPanel"><div class="box">
  <h3 data-t="settings"></h3>
  <div class="row"><label data-t="quality"></label><input type="range" id="quality" min="1" max="100"><b id="qv"></b></div>
  <div class="row"><label data-t="maxSize"></label><input type="number" id="max_size" min="16" placeholder="—"></div>
  <div class="row"><label data-t="targetMb"></label><input type="number" id="target_mb" min="0.1" step="0.1" placeholder="—"></div>
  <div class="row"><label data-t="trim"></label><input type="number" id="trim_start" min="0" step="0.1" placeholder="0"><input type="number" id="trim_end" min="0" step="0.1" placeholder="∞"></div>
  <div class="row"><label data-t="gif"></label><input type="number" id="gif_fps" min="1" max="60"><input type="number" id="gif_width" min="16" step="10"></div>
  <div class="row"><label data-t="outDir"></label><button class="act" id="outPick"></button></div>
  <div class="row"><span class="muted" data-t="setHint"></span><button class="act" id="setReset" data-t="reset"></button><button class="act" id="setClose" data-t="close"></button></div>
</div></div>

<div class="panel" id="engPanel"><div class="box">
  <h3 data-t="engines"></h3>
  <div class="muted" data-t="engHint"></div>
  <div id="engList"></div>
  <div class="row"><span></span><button class="act" id="engClose" data-t="close"></button></div>
</div></div>

"####;
