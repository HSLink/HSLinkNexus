# HSLink Nexus

HSLink Nexus manages HSLink devices running CherryDAP or ProbeX firmware.

## Device support

- CherryDAP uses HID. Select a device to configure it or use its firmware tools.
- ProbeX uses USB Bulk. HSLink Pro devices are identified by the board profile after the protocol handshake. The app connects to the first newly discovered ProbeX device when no device is selected. The initial handshake may interrupt debugging or sampling. Refreshing the same device list reuses the existing session.
- ProbeX settings depend on firmware capabilities. The upgrade page only enters CherryUF2. Copy a compatible UF2 application to the mounted drive manually.

## Device integration

The frontend registers transport adapters, auto-connect policy and pages in [catalog.ts](src/devices/catalog.ts). [DeviceManager](src/devices/manager.ts) serializes discovery and selection. Adapters in [src/backend](src/backend) bind operations to a device ID and handle configuration workflows, including reconnects and readback. Rust exposes device operations through Tauri and owns the USB handles, framing and validation.

Run frontend device tests with Node.js 22.18+ and Rust tests with Cargo.

```sh
node --test tests/devices.test.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

The optional `dual_device` test requires one idle CherryDAP device and one idle ProbeX HSLink Pro. Close other apps using their USB interfaces before running it.

```sh
cargo test --manifest-path src-tauri/Cargo.toml --lib dual_device -- --ignored
```

## Road map

- [x] Config your HSLink
- [ ] Upgrade your HSLink
- [ ] Flash MCU via HSLink
- [ ] Config offline Flash (need HSLink update)

## How to build

- make sure you have a pnpm installed, or install it
- run `pnpm install`
- run `pnpm tauri build`

## Linux udev rules

If you are using a repository-compiled deb or rpm package, you need to install 69-hslink.rules manually.

```bash
cd /usr/lib/hslink-nexus
sudo install -Dvm644 69-hslink.rules -t /usr/lib/udev/rules.d/
```

If rules fail to reload automatically, you can refresh udev rules with the command "udevadm control --reload"

Reload udev rules after rules file change:

```bash
sudo udevadm control --reload-rules
sudo udevadm trigger
```

The device group for newer versions of Linux such as Arch is `uucp`.

```bash
sudo usermod -aG uucp $USER
# or
sudo gpasswd -a $USER uucp
```

Older Linux device groups such as Ubuntu are `plugdev`

```bash
sudo usermod -aG plugdev $USER
# or
sudo gpasswd -a $USER plugdev
```

### Arch Linux

Arch Linux can install the hslink-nexus release via [AUR](https://aur.archlinux.org/packages/hslinknexus) or [self-sourcing](https://github.com/taotieren/aur-repo).

```bash
yay -Syu hslinknexus
```

Note: The package of `hslinkupper` has been installed. Install the `hslinknexus` package directly to upgrade. The new package has been replaced and dependent.

Arch Linux can install the hslink-nexus development package via the [AUR](https://aur.archlinux.org/packages/hslink-nexus-git).

```bash
yay -Syu hslink-nexus-git
```

### Debian / Ubuntu etc

```bash
pnpm install
pnpm tauri build -b deb
dpkg -i hslink-nexus*.deb
```

### RHEL / Fedora etc

```bash
pnpm install
pnpm tauri build -b rpm
rpm -ivh hslink-nexus*.rpm
```
