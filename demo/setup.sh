#!/bin/sh
# Prepares the demo: an .env with a fresh key, an empty database, and Filament's built assets.
#
# The assets (JavaScript, CSS, fonts) are Filament's own, copied unchanged from the oracle app,
# where `php artisan filament:assets` publishes them. They are not committed here.
set -eu
cd "$(dirname "$0")"

oracle=../parity/oracle
if [ ! -d "$oracle/public/js/filament" ]; then
    (cd "$oracle" && php artisan filament:assets)
fi

mkdir -p public/js public/css public/fonts storage
rm -rf public/js/filament public/css/filament public/fonts/filament
cp -R "$oracle/public/js/filament" public/js/filament
cp -R "$oracle/public/css/filament" public/css/filament
cp -R "$oracle/public/fonts/filament" public/fonts/filament

# The colour variables Filament prints into every page with `@filamentStyles`.
(cd "$oracle" && php artisan tinker --execute='echo Illuminate\Support\Facades\Blade::render("@filamentStyles");') \
    | awk '/<style>/{inside=1; next} /<\/style>/{inside=0} inside' > public/css/filament-colors.css

if [ ! -f .env ]; then
    cat > .env <<ENV
APP_NAME=filarust-demo
APP_ENV=local
APP_KEY=base64:$(openssl rand -base64 32)
APP_DEBUG=true
APP_URL=http://127.0.0.1:8770
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/demo.sqlite?mode=rwc
SESSION_DRIVER=file
CACHE_STORE=memory
QUEUE_CONNECTION=sync
ENV
fi

echo "Ready. Run: cargo run -p filarust-demo -- migrate --force && cargo run -p filarust-demo -- serve --port 8770"
