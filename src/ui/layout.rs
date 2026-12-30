pub const DOCUMENT: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="color-scheme" content="dark">
  <title>FreeCode</title>
  <style>
    :root {
      color-scheme: dark;
      font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      background: #101216;
      color: #e8eaf0;
      font-synthesis: none;
      text-rendering: optimizeLegibility;
    }

    * { box-sizing: border-box; }

    body {
      margin: 0;
      min-width: 700px;
      min-height: 100vh;
      background: #101216;
    }

    button { font: inherit; }

    .shell {
      display: grid;
      grid-template-columns: 248px minmax(0, 1fr);
      min-height: 100vh;
    }

    .sidebar {
      display: flex;
      flex-direction: column;
      gap: 28px;
      padding: 24px 16px;
      border-right: 1px solid #292d35;
      background: #15181e;
    }

    .brand {
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 0 8px;
    }

    .brand-mark {
      display: grid;
      width: 30px;
      height: 30px;
      place-items: center;
      border-radius: 9px;
      background: #b7f36b;
      color: #151a10;
      font-size: 19px;
      font-weight: 800;
    }

    .brand-name { font-size: 16px; font-weight: 700; letter-spacing: .01em; }
    .brand-subtitle { margin-top: 2px; color: #89909d; font-size: 11px; }

    .nav { display: grid; gap: 6px; }

    .nav-button {
      display: flex;
      align-items: center;
      gap: 11px;
      width: 100%;
      padding: 10px 11px;
      border: 0;
      border-radius: 7px;
      background: transparent;
      color: #aab0bc;
      text-align: left;
      cursor: pointer;
    }

    .nav-button:hover { background: #20242c; color: #f0f2f6; }
    .nav-button[aria-current="page"] { background: #252a32; color: #f0f2f6; }
    .nav-icon { width: 18px; color: #b7f36b; text-align: center; }

    button:focus-visible {
      outline: 2px solid #b7f36b;
      outline-offset: 2px;
    }

    .sidebar-section { display: grid; gap: 10px; }
    .section-label {
      padding: 0 9px;
      color: #757d8a;
      font-size: 10px;
      font-weight: 700;
      letter-spacing: .1em;
      text-transform: uppercase;
    }

    .sidebar-note {
      padding: 0 9px;
      color: #aab0bc;
      font-size: 12px;
      line-height: 1.5;
    }

    .sidebar-footer {
      margin-top: auto;
      padding: 12px 9px 0;
      border-top: 1px solid #292d35;
      color: #757d8a;
      font-size: 11px;
      line-height: 1.5;
    }

    .workspace { display: flex; min-width: 0; flex-direction: column; }

    .topbar {
      display: flex;
      min-height: 58px;
      align-items: center;
      justify-content: space-between;
      padding: 0 28px;
      border-bottom: 1px solid #292d35;
    }

    .topbar-title { color: #dce0e7; font-size: 13px; font-weight: 600; }
    .status-badge {
      padding: 5px 9px;
      border: 1px solid #41454d;
      border-radius: 999px;
      color: #aab0bc;
      font-size: 10px;
      letter-spacing: .04em;
    }

    .view {
      display: flex;
      flex: 1;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      padding: 36px;
    }

    .view[hidden] { display: none; }
    .welcome { width: min(620px, 100%); text-align: center; }

    .welcome-mark {
      display: grid;
      width: 48px;
      height: 48px;
      margin: 0 auto 20px;
      place-items: center;
      border: 1px solid #424a3b;
      border-radius: 14px;
      background: #1b2118;
      color: #b7f36b;
      font-size: 26px;
      font-weight: 800;
    }

    h1 { margin: 0; font-size: clamp(24px, 3vw, 34px); letter-spacing: -.035em; }
    .welcome-copy {
      max-width: 490px;
      margin: 13px auto 0;
      color: #9da4b1;
      font-size: 14px;
      line-height: 1.65;
    }

    .status-card {
      margin-top: 28px;
      padding: 14px 17px;
      border: 1px solid #30353e;
      border-radius: 9px;
      background: #171a20;
      color: #b2b8c2;
      font-size: 12px;
      line-height: 1.55;
      text-align: left;
    }

    .status-dot {
      display: inline-block;
      width: 7px;
      height: 7px;
      margin-right: 8px;
      border-radius: 50%;
      background: #828996;
      vertical-align: 1px;
    }

    .settings-panel { width: min(620px, 100%); align-self: flex-start; }
    .settings-panel h1 { font-size: 25px; }
    .settings-intro { margin: 10px 0 24px; color: #9da4b1; font-size: 13px; line-height: 1.6; }
    .setting-row {
      padding: 16px 0;
      border-top: 1px solid #292d35;
    }
    .setting-title { font-size: 13px; font-weight: 600; }
    .setting-detail { margin-top: 5px; color: #8d95a2; font-size: 12px; line-height: 1.5; }

    @media (max-width: 820px) {
      .shell { grid-template-columns: 205px minmax(0, 1fr); }
      .topbar { padding-right: 18px; padding-left: 18px; }
      .view { padding: 24px; }
    }

    @media (prefers-reduced-motion: reduce) {
      *, *::before, *::after { scroll-behavior: auto !important; }
    }
  </style>
</head>
<body>
  <div class="shell">
    <aside class="sidebar" aria-label="Main sidebar">
      <div class="brand">
        <div class="brand-mark" aria-hidden="true">F</div>
        <div>
          <div class="brand-name">FreeCode</div>
          <div class="brand-subtitle">AI coding agent</div>
        </div>
      </div>

      <nav class="nav" aria-label="Primary navigation">
        <button class="nav-button" type="button" data-view="chat" aria-current="page">
          <span class="nav-icon" aria-hidden="true">◈</span> Chat
        </button>
        <button class="nav-button" type="button" data-view="settings">
          <span class="nav-icon" aria-hidden="true">⚙</span> Settings
        </button>
      </nav>

      <section class="sidebar-section" aria-label="Project">
        <div class="section-label">Project</div>
        <div class="sidebar-note">No project open</div>
      </section>

      <section class="sidebar-section" aria-label="Model">
        <div class="section-label">Model</div>
        <div class="sidebar-note">No provider configured</div>
      </section>

      <div class="sidebar-footer">
        No AI model is bundled with FreeCode. Provider connections are planned
        for a later phase.
      </div>
    </aside>

    <main class="workspace">
      <header class="topbar">
        <div class="topbar-title">Development workspace</div>
        <div class="status-badge">EARLY DEVELOPMENT</div>
      </header>

      <section id="chat-view" class="view" aria-labelledby="welcome-title">
        <div class="welcome">
          <div class="welcome-mark" aria-hidden="true">F</div>
          <h1 id="welcome-title">Build with your choice of AI</h1>
          <p class="welcome-copy">
            FreeCode is a Rust-based agent shell. Connect a provider, choose a
            model, and work with a project when those capabilities are ready.
          </p>
          <div class="status-card">
            <span class="status-dot" aria-hidden="true"></span>
            This build contains the desktop interface only. Chat, provider
            connections, and development tools are not implemented yet.
          </div>
        </div>
      </section>

      <section id="settings-view" class="view" aria-labelledby="settings-title" hidden>
        <div class="settings-panel">
          <h1 id="settings-title">Settings</h1>
          <p class="settings-intro">
            FreeCode keeps application logic in Rust. Configuration can
            currently be read from the user config file; editing it here is
            not available yet.
          </p>
          <div class="setting-row">
            <div class="setting-title">AI providers</div>
            <div class="setting-detail">Provider setup and connection testing are planned.</div>
          </div>
          <div class="setting-row">
            <div class="setting-title">Conversation storage</div>
            <div class="setting-detail">Persistent conversations are not implemented yet.</div>
          </div>
          <div class="setting-row">
            <div class="setting-title">Sandbox</div>
            <div class="setting-detail">No commands are executed by this build.</div>
          </div>
        </div>
      </section>
    </main>
  </div>
  <script>
    (() => {
      const buttons = document.querySelectorAll("[data-view]");
      const views = document.querySelectorAll(".view");

      buttons.forEach((button) => {
        button.addEventListener("click", () => {
          const target = button.dataset.view;
          buttons.forEach((item) => {
            if (item === button) {
              item.setAttribute("aria-current", "page");
            } else {
              item.removeAttribute("aria-current");
            }
          });
          views.forEach((view) => {
            view.hidden = view.id !== `${target}-view`;
          });
        });
      });
    })();
  </script>
</body>
</html>"#;
