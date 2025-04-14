scalable_dir = 'hicolor' / 'scalable' / 'apps'
if get_option('profile') == 'development'
install_data(
  scalable_dir / 'org.gnome.gitlab.cheywood.Buffer.Devel.svg',
  install_dir: get_option('datadir') / 'icons' / scalable_dir
)
else
install_data(
  scalable_dir / 'org.gnome.gitlab.cheywood.Buffer.svg',
  install_dir: get_option('datadir') / 'icons' / scalable_dir
)
endif

symbolic_dir = 'hicolor' / 'symbolic' / 'apps'
install_data(
  symbolic_dir / 'org.gnome.gitlab.cheywood.Buffer-symbolic.svg',
  install_dir: get_option('datadir') / 'icons' / symbolic_dir
)
