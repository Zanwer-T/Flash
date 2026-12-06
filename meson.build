# SPDX-FileCopyrightText: 2024 Chris Heywood
# SPDX-License-Identifier: GPL-3.0-or-later

project('buffer', 'rust',
          version: '2026.3',
    meson_version: '>= 1.0.0',
  default_options: [ 'warning_level=2', 'werror=false', ],
          license: 'GPL-3.0-or-later',
)

project_id = 'org.gnome.gitlab.cheywood.Buffer'

i18n = import('i18n')
gnome = import('gnome')

dependency('glib-2.0', version: '>= 2.76')
dependency('gio-2.0', version: '>= 2.76')
dependency('gtk4', version: '>=4.16')
dependency('libadwaita-1', version: '>=1.7')
dependency('gtksourceview-5', version: '>= 5.6.0')

if get_option('profile') == 'development'
  profile = 'Devel'
  application_id = '@0@.Devel'.format(project_id)
  vcs_tag = run_command(
    ['git', 'rev-parse', '--short', 'HEAD'],
    check: false
  ).stdout().strip()
  if vcs_tag == ''
    version_suffix = '-devel'
  else
    version_suffix = '-@0@'.format (vcs_tag)
  endif
else
  application_id = project_id
  profile = ''
  version_suffix = ''
endif


subdir('data')
subdir('src')
subdir('po')

gnome.post_install(
     glib_compile_schemas: true,
    gtk_update_icon_cache: true,
  update_desktop_database: true,
)
