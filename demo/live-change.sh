#!/usr/bin/env bash
# Live demo: make a small visible change, push it, and show the pipeline and live site links.
# Usage: demo/live-change.sh "My new title"
set -euo pipefail
cd "$(dirname "$0")/.."
TIME=$(date +%H:%M)
TITLE=${1:-"Sedentary Activity Tracker - live change $TIME"}

echo "1/4 Getting the latest main..."
git checkout main
git pull --ff-only

echo "2/4 Changing the dashboard title to: $TITLE"
python3 - "$TITLE" <<'PY'
import html, re, sys
p = "frontend/index.html"
s = open(p, encoding="utf-8").read()
n = re.sub(r"<h1>[^<]*</h1>", "<h1>" + html.escape(sys.argv[1]) + "</h1>", s, count=1)
if n == s:
    sys.exit("Could not find the <h1> title in " + p)
open(p, "w", encoding="utf-8").write(n)
PY
git --no-pager diff --stat

echo "3/4 Commit and push (this starts the CI/CD pipeline)..."
git add frontend/index.html
git commit -m "Live demo: change dashboard title ($TIME)"
git push origin main

echo "4/4 Pipeline:  https://github.com/em2002ba/Sedentary-Tracker/actions"
echo "    Live site: https://em2002ba.github.io/Sedentary-Tracker/"
