Name:           dv-launcher
Version:        1.2.0
Release:        1%{?dist}
Summary:        High-performance, minimal, and privacy-first Minecraft launcher in native Rust
License:        Apache-2.0
URL:            https://mc.digitalvigital.fun
BuildArch:      x86_64

%description
Digital Vigital (DV) is a high-performance native Minecraft launcher powered
by Rust, Tauri v2, and Svelte. Featuring zero tracking, isolated modpack
profiles, 1-click Microsoft auth, and instant launch capabilities.

%install
mkdir -p %{buildroot}%{_bindir}
mkdir -p %{buildroot}%{_datadir}/applications
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/512x512/apps
mkdir -p %{buildroot}%{_datadir}/pixmaps

install -m 755 %{_sourcedir}/dv-launcher %{buildroot}%{_bindir}/dv-launcher
install -m 644 %{_sourcedir}/dv-launcher.desktop %{buildroot}%{_datadir}/applications/dv-launcher.desktop
install -m 644 %{_sourcedir}/logo.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/dv-launcher.png
install -m 644 %{_sourcedir}/logo.png %{buildroot}%{_datadir}/pixmaps/dv-launcher.png

%files
%{_bindir}/dv-launcher
%{_datadir}/applications/dv-launcher.desktop
%{_datadir}/icons/hicolor/512x512/apps/dv-launcher.png
%{_datadir}/pixmaps/dv-launcher.png

%changelog
* Sun Oct 18 2026 Digital Vigital <contact@digitalvigital.com> - 1.0.0-1
- Initial production release of Digital Vigital native Minecraft launcher
