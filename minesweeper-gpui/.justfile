set shell := ["fish", "-c"]

clean-dist:
    rm -rf dist/

check:
    cargo clippy

build: check
    cargo build --release --locked --bin minesweeper-gpui

linux-debian: build
    cargo deb -p minesweeper-gpui

linux-fedora: build
    rm -rf ../target/generate-rpm
    cd .. && cargo generate-rpm -p {{ file_name(justfile_directory()) }}

install:
    #!/usr/bin/env fish
    switch {{ os() }}
        case linux
            echo "Installing for linux"
            just install-linux
        case macos
            echo "Installing for macos"
            just bundle-macos
            open "dist/MineSweeper.dmg"
        case '*'
            echo "Unsupported OS: {{ os() }}"
    end

install-linux:
    #!/usr/bin/env fish
    if string match -rq '^ID(_LIKE)?=.*fedora' < /etc/os-release
        just install-fedora
    else if string match -rq '^ID(_LIKE)?=.*(debian|ubuntu)' < /etc/os-release
        just install-debian
    else
        echo "Unsupported Linux distribution"
        exit 1
    end

install-debian: clean-dist linux-debian
    #!/usr/bin/env fish
    set -l deb (ls ../target/debian/minesweeper-gpui*.deb)
    echo "Installing $deb"
    sudo apt reinstall "./$deb"

install-fedora: clean-dist linux-fedora
    #!/usr/bin/env fish
    set -l rpm_file (ls ../target/generate-rpm/minesweeper-gpui*.rpm)
    echo "Installing $rpm_file"
    # dnf needs "reinstall" if this exact version is already installed
    if rpm -q (rpm -qp $rpm_file) >/dev/null
        sudo dnf reinstall "./$rpm_file"
    else
        sudo dnf install "./$rpm_file"
    end

bundle-macos: clean-dist build
    mkdir -p "dist/dmg"
    mkdir -p "dist/MineSweeper.app/Contents/MacOS"
    mkdir -p "dist/MineSweeper.app/Contents/Resources"

    # Copy application files
    cp ../assets/Info.plist "dist/MineSweeper.app/Contents"
    cp ../target/release/minesweeper-gpui "dist/MineSweeper.app/Contents/MacOS"
    cp ../my-weather-tauri/icons/icon.icns dist/MineSweeper.app/Contents/Resources
    chmod +x "dist/MineSweeper.app/Contents/MacOS/minesweeper-gpui"

    # codesign --sign "MyApps" "dist/MineSweeper.app"

    # Copy app to DMG staging area
    cp -r "dist/MineSweeper.app" "dist/dmg"

    # Create temporary DMG
    hdiutil create -size 100m -fs HFS+ -volname "MineSweeper" -o "dist/temp.dmg"

    # Mount temporary DMG
    hdiutil attach "dist/temp.dmg" -mountpoint "/Volumes/MineSweeper"

    # Copy contents to DMG
    cp -r "dist/dmg/MineSweeper.app" "/Volumes/MineSweeper"

    # Create Applications shortcut
    ln -s /Applications "/Volumes/MineSweeper/Applications"

    # Unmount
    hdiutil detach "/Volumes/MineSweeper"

    # Convert to compressed DMG
    hdiutil convert "dist/temp.dmg" -format UDZO -imagekey zlib-level=9 -o "dist/MineSweeper.dmg"

    # Clean up
    rm "dist/temp.dmg"
