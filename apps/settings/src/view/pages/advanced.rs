//! 「高级」页：配置文件与数据目录、设置的导入导出，运行日志。

use bamboo_slip::taffy::{FlexDirection, NodeId, Style};
use bamboo_slip::{Button, RenderError, SettingRow, Ui, Visual, group, section_title};
use qingjian_platform::LogLevel;

use crate::i18n::tr;
use crate::message::Message;
use crate::system::action::Action;
use crate::view::Page;
use crate::view::parts::actions::{actions, with_notice};
use crate::view::parts::controls::choice;

pub fn advanced(ui: &mut Ui<Message>, page: &Page) -> Result<Vec<NodeId>, RenderError> {
    let theme = &page.theme;
    let mut out = Vec::new();

    let buttons = actions(
        ui,
        page,
        &[
            (tr("advanced.open_in_editor"), Action::OpenConfig),
            (tr("advanced.open_data_dir"), Action::OpenDataDir),
        ],
    )?;
    let row = SettingRow::new(tr("advanced.config_file"))
        .control(buttons)
        .build(ui, theme)?;
    let import = Button::new(tr("advanced.import")).build(
        ui,
        theme,
        "import-config",
        Message::ImportConfig,
    )?;
    let export = Button::new(tr("advanced.export")).build(
        ui,
        theme,
        "export-config",
        Message::ExportConfig,
    )?;
    let transfer = ui.scene().node(
        Style {
            flex_direction: FlexDirection::Row,
            gap: page.gap(8.0),
            ..Style::default()
        },
        Visual::Group,
        &[import, export],
    )?;
    let transfer = with_notice(
        ui,
        page,
        SettingRow::new(tr("advanced.transfer"))
            .info(tr("advanced.transfer_info"))
            .control(transfer),
        "config-transfer",
    )?;
    out.push(section_title(ui, theme, tr("advanced.section_config"))?);
    out.push(group(ui, theme, &[row, transfer])?);

    let level = choice(
        ui,
        page,
        "log-level",
        &LogLevel::ALL,
        page.settings.config.general.log_level,
        LogLevel::label,
        |level| Message::set("general", "log_level", level.key()),
    )?;
    let buttons = actions(
        ui,
        page,
        &[
            (tr("advanced.open_log_dir"), Action::OpenLogDir),
            (tr("advanced.export_logs"), Action::ExportLogs),
        ],
    )?;
    let rows = vec![
        SettingRow::new(tr("advanced.run_log"))
            .info(tr("advanced.run_log_info"))
            .control(level)
            .build(ui, theme)?,
        with_notice(
            ui,
            page,
            SettingRow::new(tr("advanced.log_files")).control(buttons),
            "logs",
        )?,
    ];
    out.push(section_title(ui, theme, tr("advanced.section_logs"))?);
    out.push(group(ui, theme, &rows)?);

    Ok(out)
}
