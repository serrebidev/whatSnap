#!/bin/bash
# Installs whatSnap.rpm with DNF, as the update check does, over a stand-in for an older build
# and over one for serrebidev's package, then checks that whatSnap starts. Changes the system it
# runs on, so it is only for CI.
#
# Usage: tools/linux/rpm-test.sh whatSnap.rpm
set -euo pipefail

rpm=$(realpath "$1")
work=$(mktemp -d)
for old in whatsnap serrebi-whatsnap; do
	cat > "$work/old.spec" <<EOF
Name: $old
Version: 0.2.0
Release: 1
Summary: Stand-in
License: MIT
BuildArch: noarch
%description
Stand-in.
%install
mkdir -p %{buildroot}/opt/whatsnap
echo old > %{buildroot}/opt/whatsnap/whatSnap.bin
echo old > %{buildroot}/opt/whatsnap/only-in-old
%files
/opt/whatsnap
EOF
	rpmbuild -bb --quiet --define "_topdir $work" "$work/old.spec"
	dnf -y install "$work"/RPMS/noarch/$old-0.2.0-1.noarch.rpm
	dnf -y install "$rpm"
	test "$(rpm -qf --qf '%{NAME}' /opt/whatsnap/whatSnap.bin)" = whatsnap
	test ! -e /opt/whatsnap/only-in-old
	test "$(rpm -q --qf '%{RELEASE}' whatsnap)" != 1
	if rpm -q serrebi-whatsnap; then exit 1; fi
	rpm -V whatsnap
	if [ "$old" = whatsnap ]; then dnf -y remove whatsnap; fi
done

xvfb-run -a dbus-run-session whatsnap &
sleep 20
pgrep -x whatSnap.bin
pgrep -x backend
pkill -x whatSnap.bin
