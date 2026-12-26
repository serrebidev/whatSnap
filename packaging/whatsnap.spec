# Built by tools/linux/build-rpm.sh from the files that go into whatSnap.tar.gz.
%global debug_package %{nil}
%global _build_id_links none
# The files are finished already: no stripping or other changes to them.
%global __os_install_post %{nil}
%global _binary_payload w9.gzdio

Name:           whatsnap
Version:        %{app_version}
Release:        %{app_release}
Summary:        Accessible WhatsApp client
# The backend is GPL, the rest MIT. See THIRD-PARTY-NOTICES.md.
License:        MIT AND GPL-3.0-only
URL:            https://github.com/aryanchoudharypro/whatSnap

# Everything but these is in /opt/whatsnap/lib, which other packages must not link to.
AutoReqProv:    no
Requires:       libasound.so.2()(64bit)
Requires:       libc.so.6(%{app_glibc})(64bit)
Requires:       libgcc_s.so.1()(64bit)
Recommends:     /usr/bin/pkexec
Recommends:     /usr/bin/ffmpeg

# serrebidev's package of the same program, in the same folder.
Obsoletes:      serrebi-whatsnap
Conflicts:      serrebi-whatsnap

%description
whatSnap is a lightweight WhatsApp client made to be completely usable with
screen readers and the keyboard.

%install
mkdir -p %{buildroot}/opt/whatsnap %{buildroot}%{_bindir}
cp -a %{app_bundle}/. %{buildroot}/opt/whatsnap/
ln -s ../../opt/whatsnap/whatSnap %{buildroot}%{_bindir}/whatsnap
install -Dm644 %{app_icon} %{buildroot}%{_datadir}/pixmaps/whatsnap.png
mkdir -p %{buildroot}%{_datadir}/applications
cat > %{buildroot}%{_datadir}/applications/whatsnap.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=whatSnap
Comment=Accessible WhatsApp client
Exec=/opt/whatsnap/whatSnap
Icon=whatsnap
Categories=Network;InstantMessaging;
Terminal=false
EOF

%files
%defattr(-,root,root,-)
/opt/whatsnap
%{_bindir}/whatsnap
%{_datadir}/applications/whatsnap.desktop
%{_datadir}/pixmaps/whatsnap.png
