# SPDX-FileCopyrightText: 2024 Chris Heywood
# SPDX-License-Identifier: GPL-3.0-or-later

blueprints = custom_target('blueprints',
  input: files(
    'ui/editor_search_entry.blp',
    'ui/editor_search_header_bar.blp',
    'ui/editor_text_view.blp',
    'ui/font_size_selector.blp',
    'ui/preferences_dialog.blp',
    'ui/theme_selector.blp',
    'ui/timed_revealer_notification.blp',
    'ui/window.blp',
  ),
  output: '.',
  command: [find_program('blueprint-compiler'), 'batch-compile', '--minify', '@OUTPUT@', '@CURRENT_SOURCE_DIR@', '@INPUT@'],
)

pkgdatadir = get_option('prefix') / get_option('datadir') / meson.project_name()

desktop_conf = configuration_data()
desktop_conf.set('ICON', application_id)
desktop_file = i18n.merge_file(
        input: configure_file(
                  input: files(project_id + '.desktop.in.in'),
                 output: project_id + '.desktop.in',
          configuration: desktop_conf
        ),
       output: '@0@.desktop'.format(application_id),
       po_dir: join_paths(meson.project_source_root(), 'po'),
         type: 'desktop',
      install: true,
  install_dir: get_option('datadir') / 'applications'
)


desktop_utils = find_program('desktop-file-validate', required: false)
if desktop_utils.found()
  test('Validate desktop file', desktop_utils, args: [desktop_file])
endif

metainfo_conf = configuration_data()
metainfo_conf.set('APPID', application_id)
metainfo_conf.set('GETTEXT_PACKAGE', 'buffer')
appstream_file = i18n.merge_file(
         input: configure_file(
                     input: files(project_id + '.metainfo.xml.in.in'),
                    output: project_id + '.metainfo.xml.in',
             configuration: metainfo_conf
         ),
       output: application_id + '.metainfo.xml',
       po_dir: join_paths(meson.project_source_root(), 'po'),
      install: true,
  install_dir: get_option('datadir') / 'metainfo',
)

appstreamcli = find_program('appstreamcli', required: false, disabler: true)
test('Validate appstream file', appstreamcli,
     args: ['validate', '--no-net', '--explain', appstream_file])

gschema_conf = configuration_data()
gschema_conf.set('APP_ID', application_id)
configure_file(
            input: '@0@.gschema.xml.in'.format(project_id),
           output: '@0@.gschema.xml'.format(application_id),
    configuration: gschema_conf,
          install: true,
      install_dir: get_option('datadir') / 'glib-2.0' / 'schemas'
)

compile_schemas = find_program('glib-compile-schemas', required: false, disabler: true)
test('Validate schema file',
     compile_schemas,
     args: ['--strict', '--dry-run', meson.current_source_dir()])

service_conf = configuration_data()
service_conf.set('bindir', get_option('prefix') / get_option('bindir'))
service_conf.set('APP_ID', application_id)
configure_file(
          input: '@0@.service.in'.format(project_id),
         output: '@0@.service'.format(application_id),
  configuration: service_conf,
    install_dir: get_option('datadir') / 'dbus-1' / 'services'
)

gnome.compile_resources('buffer',
  'buffer.gresource.xml',
  gresource_bundle: true,
  install: true,
  install_dir: pkgdatadir,
  dependencies: blueprints,
)

# Install sourceview styles
styles_dir = get_option('datadir') / 'gtksourceview-5' / 'styles'
install_data('gtksourceview-5/styles/buffer.xml', install_dir: styles_dir)
install_data('gtksourceview-5/styles/buffer-dark.xml', install_dir: styles_dir)
install_data('gtksourceview-5/styles/buffer-high-contrast.xml', install_dir: styles_dir)
install_data('gtksourceview-5/styles/buffer-high-contrast-dark.xml', install_dir: styles_dir)

subdir('icons')
