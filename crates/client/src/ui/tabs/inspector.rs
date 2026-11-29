use crate::context::Context;
use crate::ui::styles;
use crate::ui::tabs::Tab;
use dpi::protocols::ProtocolId;
use dpi::protocols::http::HttpDto;
use egui::{Grid, RichText, ScrollArea};
use strum::IntoEnumIterator;

pub struct InspectorTab {
    protocol_chosen: ProtocolId,
    page: usize,
}

impl Default for InspectorTab {
    fn default() -> Self {
        Self {
            protocol_chosen: ProtocolId::Arp,
            page: 1,
        }
    }
}

impl InspectorTab {
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        self.tab_heading(ui, ctx);

        match self.protocol_chosen {
            ProtocolId::Arp => self.arp_view(ui, ctx),
            ProtocolId::DHCPv4 => self.dhcpv4_view(ui, ctx),
            ProtocolId::DHCPv6 => self.dhcpv6_view(ui, ctx),
            ProtocolId::DNS => self.dns_view(ui, ctx),
            ProtocolId::Ethernet => self.ethernet_view(ui, ctx),
            ProtocolId::HTTP => self.http_view(ui, ctx),
            ProtocolId::ICMPv4 => self.icmpv4_view(ui, ctx),
            ProtocolId::ICMPv6 => self.icmpv6_view(ui, ctx),
            ProtocolId::IPv4 => self.ipv4_view(ui, ctx),
            ProtocolId::IPv6 => self.ipv6_view(ui, ctx),
            ProtocolId::TCP => self.tcp_view(ui, ctx),
            ProtocolId::UDP => self.udp_view(ui, ctx),
        }
    }

    fn protocol_view<T, F>(
        &mut self, ui: &mut egui::Ui, storage: &mut Vec<T>, grid_id: &str,
        num_columns: usize, headings: &[&str], mut render_row: F,
    ) where
        F: FnMut(&mut egui::Ui, usize, &T),
    {
        if self.clear_pages_buttons(ui, storage) {
            return;
        }

        // Table
        ScrollArea::both()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                Grid::new(grid_id)
                    .striped(true)
                    .num_columns(num_columns)
                    .show(ui, |ui| {
                        // Headings row
                        if !storage.is_empty() {
                            for &h in headings {
                                ui.label(styles::heading::grid(&t!(h)));
                            }
                            ui.end_row();
                        }

                        // Data rows
                        for (id, packet) in
                            Self::page_slice(storage, self.page).iter().enumerate()
                        {
                            render_row(
                                ui,
                                (self.page - 1)
                                    .saturating_mul(Self::PAGE_SIZE)
                                    .saturating_add(id + 1),
                                packet,
                            );
                            ui.end_row();
                        }
                    });
            });
    }

    pub fn arp_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.arp;
        self.protocol_view(
            ui,
            storage,
            "Inspector.Arp.Packets",
            6,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.Arp.Operation",
                "Tab.Inspector.Protocol.Arp.IpSender",
                "Tab.Inspector.Protocol.Arp.IpTarget",
                "Tab.Inspector.Protocol.Arp.MacSender",
                "Tab.Inspector.Protocol.Arp.MacTarget",
            ],
            |ui, id, packet| {
                ui.label(id.to_string());
                ui.label(packet.operation.to_string());
                ui.label(packet.sender_ip.to_string());
                ui.label(packet.target_ip.to_string());
                ui.label(packet.sender_mac.to_string());
                ui.label(packet.target_mac.to_string());
            },
        );
    }

    pub fn dhcpv4_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.dhcpv4;
        self.protocol_view(
            ui,
            storage,
            "Inspector.DHCPv4.Packets",
            7,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.DHCPv4.MessageType",
                "Tab.Inspector.Protocol.DHCPv4.OldClientAddress",
                "Tab.Inspector.Protocol.DHCPv4.NewClientAddress",
                "Tab.Inspector.Protocol.DHCPv4.ServerAddress",
                "Tab.Inspector.Protocol.DHCPv4.RelayAgentAddress",
                "Tab.Inspector.Protocol.DHCPv4.ClientMAC",
            ],
            |ui, id, packet| {
                ui.label(id.to_string());
                ui.label(packet.message_type.to_string());
                ui.label(packet.old_client_address.to_string());
                ui.label(packet.new_client_address.to_string());
                ui.label(packet.server_address.to_string());
                ui.label(packet.relay_agent_address.to_string());
                ui.label(packet.hardware_address_client.to_string());
            },
        );
    }

    pub fn dhcpv6_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.dhcpv6;
        self.protocol_view(
            ui,
            storage,
            "Inspector.DHCPv6.Packets",
            2,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.DHCPv6.MessageType",
            ],
            |ui, id, packet| {
                ui.label(id.to_string());
                ui.label(packet.message_type.to_string());
            },
        );
    }

    #[allow(clippy::too_many_lines, reason = "DNS view renders many header fields")]
    pub fn dns_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.dns;
        if self.clear_pages_buttons(ui, storage) {
            return;
        }

        // Table
        ScrollArea::both()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                // Data rows
                for (index, packet) in
                    Self::page_slice(storage, self.page).iter().enumerate()
                {
                    let record_number = (self.page - 1)
                        .saturating_mul(Self::PAGE_SIZE)
                        .saturating_add(index + 1);

                    ui.collapsing(format!("DNS Packet #{record_number}"), |ui| {
                        Grid::new(format!("DNS-Headers-{record_number}"))
                            .striped(false)
                            .num_columns(4)
                            .show(ui, |ui| {
                                ui.label(styles::heading::grid(&t!(
                                    "Tab.Inspector.Protocol.DNS.MessageType"
                                )));
                                ui.label(styles::heading::grid(&t!(
                                    "Tab.Inspector.Protocol.DNS.OperationCode"
                                )));
                                ui.label(styles::heading::grid(&t!(
                                    "Tab.Inspector.Protocol.DNS.AuthoritativeAnswer"
                                )));
                                ui.label(styles::heading::grid(&t!(
                                    "Tab.Inspector.Protocol.DNS.ResponseCode"
                                )));
                                ui.end_row();

                                ui.label(packet.message_type.to_string());
                                ui.label(packet.operation_code.to_string());
                                if packet.authoritative_answer {
                                    ui.label("+")
                                } else {
                                    ui.label("-")
                                };
                                ui.label(packet.response_code.to_string());
                                ui.end_row();
                            });

                        let question_section_len = packet.question_section.len();
                        if !question_section_len > 0 {
                            ui.label(format!(
                                "{} ({}: {})",
                                t!("Tab.Inspector.Protocol.DNS.Question"),
                                t!("Tab.Inspector.Protocol.DNS.Records"),
                                question_section_len
                            ));
                            Grid::new(format!("DNS-Headers-Question-{record_number}"))
                                .striped(false)
                                .num_columns(4)
                                .show(ui, |ui| {
                                    ui.label(styles::heading::grid(&t!(
                                        "Tab.Inspector.Label.Number"
                                    )));
                                    ui.label(styles::heading::grid(&t!(
                                        "Tab.Inspector.Protocol.DNS.Question.Name"
                                    )));
                                    ui.label(styles::heading::grid(&t!(
                                        "Tab.Inspector.Protocol.DNS.Question.EntryType"
                                    )));
                                    ui.label(styles::heading::grid(&t!(
                                        "Tab.Inspector.Protocol.DNS.Question.Class"
                                    )));
                                    ui.end_row();

                                    for (index, question) in
                                        packet.question_section.iter().enumerate()
                                    {
                                        ui.label((index + 1).to_string());
                                        ui.label(question.name.clone());
                                        ui.label(question.entry_type.to_string());
                                        ui.label(question.class.to_string());
                                        ui.end_row();
                                    }
                                });
                        }

                        Self::dns_record_view(
                            ui,
                            record_number,
                            "Answer",
                            "Tab.Inspector.Protocol.DNS.Answer",
                            &packet.answer_section,
                        );
                        Self::dns_record_view(
                            ui,
                            record_number,
                            "Authority",
                            "Tab.Inspector.Protocol.DNS.Authority",
                            &packet.authority_section,
                        );
                        Self::dns_record_view(
                            ui,
                            record_number,
                            "Additional",
                            "Tab.Inspector.Protocol.DNS.Additional",
                            &packet.additional_section,
                        );
                    });
                }
            });
    }

    fn dns_record_view(
        ui: &mut egui::Ui, packet_id: usize, section_id: &str, name: &str,
        section: &[dpi::protocols::dns::ResourceRecord],
    ) {
        let len = section.len();
        if len > 0 {
            ui.label(format!(
                "{} ({}: {})",
                t!(name),
                t!("Tab.Inspector.Protocol.DNS.Records"),
                len
            ));
            Grid::new(format!("DNS-Records-{section_id}-{packet_id}"))
                .striped(false)
                .num_columns(6)
                .show(ui, |ui| {
                    ui.label(styles::heading::grid(&t!("Tab.Inspector.Label.Number")));
                    ui.label(styles::heading::grid(&t!(
                        "Tab.Inspector.Protocol.DNS.Record.Name"
                    )));
                    ui.label(styles::heading::grid(&t!(
                        "Tab.Inspector.Protocol.DNS.Record.RecordType"
                    )));
                    ui.label(styles::heading::grid(&t!(
                        "Tab.Inspector.Protocol.DNS.Record.Class"
                    )));
                    ui.label(styles::heading::grid(&t!(
                        "Tab.Inspector.Protocol.DNS.Record.TimeToLive"
                    )));
                    ui.label(styles::heading::grid(&t!(
                        "Tab.Inspector.Protocol.DNS.Record.Data"
                    )));
                    ui.end_row();

                    for (index, record) in section.iter().enumerate() {
                        ui.label((index + 1).to_string());
                        ui.label(record.name.clone());
                        ui.label(record.record_type.to_string());
                        ui.label(record.class.to_string());
                        ui.label(record.time_to_live.to_string());
                        ui.label(record.data.to_string());
                        ui.end_row();
                    }
                });
        }
    }

    pub fn ethernet_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.ethernet;
        self.protocol_view(
            ui,
            storage,
            "Inspector.Ethernet.Packets",
            7,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.Ethernet.MacSender",
                "Tab.Inspector.Protocol.Ethernet.MacTarget",
                "Tab.Inspector.Protocol.IpSender",
                "Tab.Inspector.Protocol.IpTarget",
            ],
            |ui, id, locator| {
                let (source_ip, target_ip) = locator.ip_to_string();
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(source_mac);
                ui.label(target_mac);
                ui.label(source_ip);
                ui.label(target_ip);
            },
        );
    }

    pub fn http_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.http;
        if self.clear_pages_buttons(ui, storage) {
            return;
        }

        // Table
        ScrollArea::both()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                // Data rows
                for (index, (packet, locator)) in
                    Self::page_slice(storage, self.page).iter().enumerate()
                {
                    let record_number = (self.page - 1)
                        .saturating_mul(Self::PAGE_SIZE)
                        .saturating_add(index + 1);

                    ui.collapsing(format!("HTTP Packet #{record_number}"), |ui| {
                        Grid::new(format!("HTTP-Packet-{record_number}"))
                            .striped(false)
                            .num_columns(4)
                            .show(ui, |ui| {
                                match packet {
                                    HttpDto::Request(_) => {
                                        ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.HTTP.Request.Method"
                                        )));
                                        ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.HTTP.Request.Target"
                                        )));
                                    },
                                    HttpDto::Response(_) => {
                                        ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.HTTP.Response.StatusCode"
                                        )));
                                        ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.HTTP.Response.Reason"
                                        )));
                                    },
                                }
                                ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.IpSender"
                                        )));
                                ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.IpTarget"
                                        )));
                                ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.MacSender"
                                        )));
                                ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.MacTarget"
                                        )));
                                ui.end_row();

                                let (source_ip, target_ip) = locator.ip_to_string();
                                let (source_mac, target_mac) =
                                    locator.mac_to_string(&ctx.net_storage.devices.aliases);
                                match packet {
                                    HttpDto::Request(request) => {
                                        ui.label(request.method.to_string());
                                        ui.label(request.target.clone());
                                    },
                                    HttpDto::Response(response) => {
                                        ui.label(response.status_code.to_string());
                                        ui.label(response.reason.clone());
                                    },
                                }
                                ui.label(source_ip);
                                ui.label(target_ip);
                                ui.label(source_mac);
                                ui.label(target_mac);
                                ui.end_row();
                            });

                        let headers = match packet {
                            HttpDto::Request(value) => &value.headers,
                            HttpDto::Response(value) => &value.headers,
                        };
                        if !headers.is_empty() {
                            ui.label(styles::heading::grid(&t!(
                                            "Tab.Inspector.Protocol.HTTP.Headers"
                                        )));
                            Grid::new(format!("HTTP-Headers-{record_number}"))
                                .striped(false)
                                .num_columns(2)
                                .show(ui, |ui| {
                                    for header in headers {
                                        ui.label(&header.0);
                                        ui.label(&header.1);
                                        ui.end_row();
                                    }
                                });
                        }
                    });
                }
            });
    }

    pub fn icmpv4_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.icmpv4;
        self.protocol_view(
            ui,
            storage,
            "Inspector.ICMPv4.Packets",
            7,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.ICMPv4.MessageType",
                "Tab.Inspector.Protocol.ICMPv4.Code",
                "Tab.Inspector.Protocol.IpSender",
                "Tab.Inspector.Protocol.IpTarget",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_ip, target_ip) = locator.ip_to_string();
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.message_type.to_string());
                ui.label(packet.code.to_string());
                ui.label(source_ip);
                ui.label(target_ip);
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    pub fn icmpv6_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.icmpv6;
        self.protocol_view(
            ui,
            storage,
            "Inspector.ICMPv6.Packets",
            7,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.ICMPv6.MessageType",
                "Tab.Inspector.Protocol.ICMPv6.Code",
                "Tab.Inspector.Protocol.IpSender",
                "Tab.Inspector.Protocol.IpTarget",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_ip, target_ip) = locator.ip_to_string();
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.message_type.to_string());
                ui.label(packet.code.to_string());
                ui.label(source_ip);
                ui.label(target_ip);
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    pub fn ipv4_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.ipv4;
        self.protocol_view(
            ui,
            storage,
            "Inspector.IPv4.Packets",
            6,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.IPv4.AddressSource",
                "Tab.Inspector.Protocol.IPv4.AddressDestination",
                "Tab.Inspector.Protocol.IPv4.TimeToLive",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.address_source.to_string());
                ui.label(packet.address_destination.to_string());
                ui.label(packet.time_to_live.to_string());
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    pub fn ipv6_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.ipv6;
        self.protocol_view(
            ui,
            storage,
            "Inspector.IPv6.Packets",
            6,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.IPv6.AddressSource",
                "Tab.Inspector.Protocol.IPv6.AddressDestination",
                "Tab.Inspector.Protocol.IPv6.HopLimit",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.address_source.to_string());
                ui.label(packet.address_destination.to_string());
                ui.label(packet.hop_limit.to_string());
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    pub fn tcp_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.tcp;
        self.protocol_view(
            ui,
            storage,
            "Inspector.TCP.Packets",
            8,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.TCP.PortSource",
                "Tab.Inspector.Protocol.TCP.PortDestination",
                "Tab.Inspector.Protocol.TCP.PossibleApplication",
                "Tab.Inspector.Protocol.IpSender",
                "Tab.Inspector.Protocol.IpTarget",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_ip, target_ip) = locator.ip_to_string();
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.port_source.to_string());
                ui.label(packet.port_destination.to_string());
                ui.label(&packet.possible_application);
                ui.label(source_ip);
                ui.label(target_ip);
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    pub fn udp_view(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        let storage = &mut ctx.net_storage.inspector.udp;
        self.protocol_view(
            ui,
            storage,
            "Inspector.UDP.Packets",
            8,
            &[
                "Tab.Inspector.Label.Number",
                "Tab.Inspector.Protocol.UDP.PortSource",
                "Tab.Inspector.Protocol.UDP.PortDestination",
                "Tab.Inspector.Protocol.UDP.PossibleApplication",
                "Tab.Inspector.Protocol.IpSender",
                "Tab.Inspector.Protocol.IpTarget",
                "Tab.Inspector.Protocol.MacSender",
                "Tab.Inspector.Protocol.MacTarget",
            ],
            |ui, id, package| {
                let packet = &package.0;
                let locator = &package.1;
                let (source_ip, target_ip) = locator.ip_to_string();
                let (source_mac, target_mac) =
                    locator.mac_to_string(&ctx.net_storage.devices.aliases);

                ui.label(id.to_string());
                ui.label(packet.port_source.to_string());
                ui.label(packet.port_destination.to_string());
                ui.label(&packet.possible_application);
                ui.label(source_ip);
                ui.label(target_ip);
                ui.label(source_mac);
                ui.label(target_mac);
            },
        );
    }

    fn tab_heading(&mut self, ui: &mut egui::Ui, ctx: &mut Context) {
        ui.add_space(styles::space::TAB);

        ui.columns_const(|[left, _, right]| {
            left.horizontal_wrapped(|ui| {
                ui.heading(
                    RichText::new(Tab::Inspector.to_string().as_str())
                        .size(styles::heading::HUGE),
                );
            });

            right.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if ui.button(t!("Button.Clear")).clicked() {
                    ctx.net_storage.inspector.clear();
                    self.page = 1;
                }
            });
        });
    }

    fn clear_pages_buttons<T>(
        &mut self, ui: &mut egui::Ui, storage: &mut Vec<T>,
    ) -> bool {
        let mut to_restart = false;

        Grid::new("").num_columns(8).striped(false).show(ui, |ui| {
            if storage.is_empty() {
                ui.label(format!("{}:", t!("Tab.Inspector.Label.Protocol")));
            }

            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ComboBox::from_id_salt("Combobox.Inspector.Protocols")
                    .selected_text(self.protocol_chosen.to_string())
                    .show_ui(ui, |ui| {
                        for protocol in ProtocolId::iter() {
                            if ui
                                .selectable_value(
                                    &mut self.protocol_chosen,
                                    protocol,
                                    protocol.to_string(),
                                )
                                .clicked()
                            {
                                self.page = 1;
                                to_restart = true;
                            }
                        }
                    });
            });

            // Clear button or empty label
            if storage.is_empty() {
                ui.label(RichText::new(t!("Tab.Inspector.Label.Empty")).italics());
            } else {
                let total_pages = Self::total_pages(storage.len());

                for (delta, label) in [(-5, "⏪"), (-1, "◀")] {
                    self.page_button(ui, delta, label, total_pages);
                }
                ui.label(format!("Page {} of {} total", self.page, total_pages));
                for (delta, label) in [(1, "▶"), (5, "⏩")] {
                    self.page_button(ui, delta, label, total_pages);
                }
                if ui.button(t!("Button.Clear")).clicked() {
                    self.page = 1;
                    storage.clear();
                    to_restart = true;
                }
            }
            ui.end_row();
        });

        to_restart
    }

    const PAGE_SIZE: usize = 100;
    fn page_slice<T>(items: &[T], page: usize) -> &[T] {
        let start = page.saturating_sub(1).saturating_mul(Self::PAGE_SIZE);
        let end = start.saturating_add(Self::PAGE_SIZE).min(items.len());
        items.get(start..end).unwrap_or_default()
    }

    fn page_button(
        &mut self, ui: &mut egui::Ui, delta: isize, label: &str, total_pages: usize,
    ) {
        let target = self
            .page
            .checked_add_signed(delta)
            .filter(|page| (1..=total_pages).contains(page));
        if ui
            .add_enabled(target.is_some(), egui::Button::new(label))
            .clicked()
            && let Some(page) = target
        {
            self.page = page;
        }
    }

    fn total_pages(total_items: usize) -> usize {
        let pages = total_items.div_ceil(Self::PAGE_SIZE);
        usize::max(1, pages)
    }
}
