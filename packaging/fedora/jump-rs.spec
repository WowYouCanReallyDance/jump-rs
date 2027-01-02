%global debug_package %{nil}
%global _build_id_links none
%global repo_url https://github.com/WowYouCanReallyDance/jump-rs

Name:           jump-rs
Version:        0.1.7
Release:        1%{?dist}
Summary:        Jump to a directory using a mnemonic tag
License:        MIT OR Apache-2.0
URL:            %{repo_url}
Source0:        %{repo_url}/releases/download/v%{version}/jump-rs-v%{version}-linux-amd64.tar.gz
Source1:        %{repo_url}/releases/download/v%{version}/jump-rs-v%{version}-linux-arm64.tar.gz
Source2:        %{repo_url}/raw/v%{version}/LICENSE-MIT
Source3:        %{repo_url}/raw/v%{version}/LICENSE-APACHE

ExclusiveArch:  x86_64 aarch64
AutoReqProv:    no

%description
jump-rs marks directories with short tags and lets you jump to them with a
single command. It is a small, daemon-less CLI written in Rust: one static
binary, no database, no background process.

%prep
%setup -q -T -c
mkdir -p _stage
%ifarch x86_64
tar -xzf %{SOURCE0} -C _stage
%endif
%ifarch aarch64
tar -xzf %{SOURCE1} -C _stage
%endif
cp %{SOURCE2} LICENSE-MIT
cp %{SOURCE3} LICENSE-APACHE

%build
# Prebuilt static binary from the GitHub Release; nothing to build.

%install
install -D -m 0755 _stage/jump-rs %{buildroot}%{_bindir}/jump-rs

%files
%{_bindir}/jump-rs
%license LICENSE-MIT LICENSE-APACHE

%changelog
* Sat Jan 02 2027 WowYouCanReallyDance <58836792+WowYouCanReallyDance@users.noreply.github.com> - 0.1.7-1
- Initial package
