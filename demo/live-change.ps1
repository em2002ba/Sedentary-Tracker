# Live demo: make a small visible change, push it, and open the pipeline and the live site.
# Run from VS Code: Terminal > Run Task > "Live demo: change and push"
# or in a terminal:   powershell -ExecutionPolicy Bypass -File demo\live-change.ps1 "My new title"
param([string]$Title = "")

$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)

$time = Get-Date -Format "HH:mm"
if ($Title -eq "") { $Title = "Sedentary Activity Tracker - live change $time" }

Write-Host "1/4 Getting the latest main..." -ForegroundColor Cyan
git checkout main
git pull --ff-only

Write-Host "2/4 Changing the dashboard title to: $Title" -ForegroundColor Cyan
$file = "frontend/index.html"
$html = [System.IO.File]::ReadAllText((Resolve-Path $file))
$new = [regex]::Replace($html, "<h1>[^<]*</h1>", "<h1>$([System.Net.WebUtility]::HtmlEncode($Title))</h1>", 1)
if ($new -eq $html) { throw "Could not find the <h1> title in $file" }
[System.IO.File]::WriteAllText((Resolve-Path $file), $new)
git --no-pager diff --stat

Write-Host "3/4 Commit and push (this starts the CI/CD pipeline)..." -ForegroundColor Cyan
git add $file
git commit -m "Live demo: change dashboard title ($time)"
git push origin main

Write-Host "4/4 Opening the pipeline and the live site..." -ForegroundColor Cyan
Start-Process "https://github.com/em2002ba/Sedentary-Tracker/actions"
Start-Process "https://em2002ba.github.io/Sedentary-Tracker/"
Write-Host "Done. Watch the run in Actions; the live site switches to the new version by itself." -ForegroundColor Green
