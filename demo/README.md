# Live demo: push a change and watch it go live

This folder makes the presentation demo one click: change something, push it, and show
the CI/CD pipeline test and deploy it while the audience watches.

## One-time setup on your computer

1. Install Git (https://git-scm.com) if it is not installed.
2. In Visual Studio Code: `Ctrl+Shift+P` > **Git: Clone** >
   `https://github.com/em2002ba/Sedentary-Tracker` > choose a folder > **Open**.
3. Do one rehearsal (below). The first push asks you to sign in to GitHub; do that before the talk.

## In the presentation

1. About 15 minutes before: GitHub > **Actions** > **CI/CD Pipeline** > **Run workflow**
   (branch `main`, 60 minutes), so version 1 is already live.
2. Open the live site: https://em2002ba.github.io/Sedentary-Tracker/
3. In VS Code: **Terminal** > **Run Task...** > **Live demo: change and push**.
   It changes the dashboard title, commits, pushes to `main`, and opens the pipeline and
   the live site. To choose the title yourself:
   `powershell -ExecutionPolicy Bypass -File demo\live-change.ps1 "Hello Professor"`
4. In **Actions**, open the new run: Lint, Build & Test and the security scan run side by
   side, then Docker, then Deploy. Green means passed.
5. The live site switches to the new version by itself ("New version deployed"), with the
   new title and the new version number in the header.

You can also make the change by hand (any file), then commit and push in VS Code's
Source Control panel: the pipeline runs the same way.
