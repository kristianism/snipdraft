%{!?snipdraft_version:%global snipdraft_version 0.1.1}

Name:           snipdraft
Version:        %{snipdraft_version}
Release:        1%{?dist}
Summary:        Local-only native Linux screenshot capture, annotation, and OCR utility
License:        MIT
URL:            https://github.com/kristianism/snipdraft
Source0:        snipdraft-%{version}.tar.gz

%if 0%{?fedora}
BuildRequires:  gcc cargo rust rpm-build pkgconf-pkg-config gtk4-devel cairo-devel desktop-file-utils appstream
Requires:       gtk4 >= 4.10
Requires:       cairo
Requires:       tesseract
Requires:       tesseract-langpack-eng
%endif

%if 0%{?suse_version}
BuildRequires:  gcc cargo rust rpm-build pkgconf-pkg-config gtk4-devel cairo-devel desktop-file-utils AppStream
Requires:       libgtk-4-1 >= 4.10
Requires:       libcairo2
Requires:       tesseract-ocr
Requires:       tesseract-ocr-traineddata-eng
%endif

%description
Snipdraft captures a selected screen region, saves it locally, provides
simple annotations, and reads text with local Tesseract OCR. Screenshots are
saved under Pictures/Snipdraft with no account, telemetry, or upload support.

%prep
%setup -q

%build
cargo build --release --locked

%install
install -Dm755 target/release/snipdraft %{buildroot}%{_bindir}/snipdraft
install -Dm644 assets/io.github.kristianism.Snipdraft.desktop %{buildroot}%{_datadir}/applications/io.github.kristianism.Snipdraft.desktop
install -Dm644 assets/io.github.kristianism.Snipdraft.metainfo.xml %{buildroot}%{_datadir}/metainfo/io.github.kristianism.Snipdraft.metainfo.xml
install -Dm644 assets/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg
install -d %{buildroot}%{_datadir}/icons/hicolor/scalable/actions
install -m644 assets/icons/hicolor/scalable/actions/*.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/actions/

%files
%{_bindir}/snipdraft
%{_datadir}/applications/io.github.kristianism.Snipdraft.desktop
%{_datadir}/metainfo/io.github.kristianism.Snipdraft.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg
%{_datadir}/icons/hicolor/scalable/actions/snipdraft-*.svg
%license LICENSE
%doc packaging/copyright

%changelog
* Tue Dec 29 2026 Kristian <kristianism@pm.me> - 0.1.1-1
- Patch release: title-bar drag threshold and OCR quote handling
* Fri Dec 25 2026 Kristian <kristianism@pm.me> - 0.1.0-1
- Initial RPM packaging
