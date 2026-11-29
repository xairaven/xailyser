use crate::context::Context;
use crate::net::inspector::ProtocolsRegistered;
use crate::ui::styles;
use crate::ui::tabs::Tab;
use egui::{Grid, RichText, ScrollArea};
use strum::IntoEnumIterator;

#[derive(Default)]
pub struct StatsTab;

impl StatsTab {
    #[allow(
        clippy::unused_self,
        reason = "Same `show` interface as the other tabs"
    )]
    pub fn show(&self, ui: &mut egui::Ui, ctx: &Context) {
        Self::tab_heading(ui);

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.columns_const(|[left, right]| {
                    left.vertical(|ui| {
                        Self::protocols_view(ui, ctx);
                    });

                    right.vertical(|ui| {
                        Self::main_statistics_view(ui, ctx);
                    });
                });
            });
    }

    fn main_statistics_view(ui: &mut egui::Ui, ctx: &Context) {
        ui.heading(format!("{}.", t!("Tab.Stats.Main.Header")));
        Grid::new("StatsMain")
            .striped(false)
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(format!("{}:", t!("Tab.Stats.Main.Captured")));
                ui.label(ctx.net_storage.inspector.ethernet.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.Records")));
                ui.label(ctx.net_storage.inspector.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.DeviceAliases")));
                ui.label(ctx.net_storage.devices.list.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.DevicesFound")));
                ui.label(ctx.net_storage.devices.aliases.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.ConnectionProfiles")));
                ui.label(ctx.profiles_storage.profiles.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.Ports")));
                ui.label(ctx.net_storage.lookup.port_service.len().to_string());
                ui.end_row();

                ui.label(format!("{}:", t!("Tab.Stats.Main.Vendors")));
                ui.label(ctx.net_storage.lookup.vendors_amount.to_string());
                ui.end_row();
            });
    }

    fn protocols_view(ui: &mut egui::Ui, ctx: &Context) {
        ui.heading(format!("{}:", t!("Tab.Stats.Protocols.Header")));
        Grid::new("Stats.Protocols.Grid")
            .striped(false)
            .num_columns(2)
            .show(ui, |ui| {
                for protocol in ProtocolsRegistered::iter() {
                    ui.label(format!("{protocol}:"));
                    ui.label(format!(
                        "{}",
                        ctx.net_storage.inspector.records_captured(&protocol)
                    ));
                    ui.end_row();
                }
            });
    }

    fn tab_heading(ui: &mut egui::Ui) {
        ui.add_space(styles::space::TAB);
        ui.heading(
            RichText::new(Tab::Stats.to_string().as_str()).size(styles::heading::HUGE),
        );
    }
}
