#!/bin/sh
# Packages target/release/jsonscope as an AppImage in dist/.
# Needs curl and libxkbcommon-x11-0; run from the repository root.
set -eu

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/JSONScope.AppDir"

install -Dm755 target/release/jsonscope "$app/usr/bin/jsonscope"
install -Dm644 LICENSE "$app/usr/share/doc/jsonscope/LICENSE"
cp packaging/linux/jsonscope.desktop packaging/linux/jsonscope.svg "$app/"

# Loaded at run time on X11; bundled only as a fallback for systems without it.
libdir=/usr/lib/x86_64-linux-gnu
for lib in libxkbcommon.so.0 libxkbcommon-x11.so.0; do
    install -Dm644 "$libdir/$lib" "$app/usr/lib/$lib"
done

cat > "$app/AppRun" <<'RUN'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
# Prefer the system copy: an older one cannot read newer locale files.
if ! PATH="$PATH:/sbin:/usr/sbin" ldconfig -p 2>/dev/null | grep -q 'libxkbcommon-x11\.so\.0'; then
    export LD_LIBRARY_PATH="$here/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
exec "$here/usr/bin/jsonscope" "$@"
RUN
chmod +x "$app/AppRun"

curl -fsSL -o "$work/appimagetool" \
    https://github.com/AppImage/appimagetool/releases/download/1.9.0/appimagetool-x86_64.AppImage
chmod +x "$work/appimagetool"

mkdir -p dist
ARCH=x86_64 "$work/appimagetool" --appimage-extract-and-run "$app" dist/JSONScope-x86_64.AppImage
