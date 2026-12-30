//! Pembangun daftar baris panel samping (AI, Prompt, Jejak, Kapsul, Klaim, Pantau, Izin).

use super::*;

impl App {
    /// Baris panel sesuai tab panel aktif. Selama EDIT multiline
    /// berjalan, baris panel menjadi tombol Simpan/Batal di atas
    /// kotak isian.
    pub fn panel_entries(&self) -> Vec<PanelEntry> {
        if self.edit_mode.is_multi() {
            return self.multi_edit_entries();
        }
        match self.panel_tab {
            PanelTab::Ai => self.ai_entries(),
            PanelTab::Prompt => self.prompt_entries(),
            PanelTab::Jejak => self.jejak_entries(),
            PanelTab::Kapsul => self.kapsul_entries(),
            PanelTab::Klaim => self.klaim_entries(),
            PanelTab::Pantau => self.pantau_entries(),
            PanelTab::Izin => self.izin_entries(),
            PanelTab::Hemat
            | PanelTab::Unduhan
            | PanelTab::Byok
            | PanelTab::Ekstensi
            | PanelTab::Musik => Vec::new(),
        }
    }

    /// Baris di atas EDIT multiline: konteks + Simpan/Batal.
    fn multi_edit_entries(&self) -> Vec<PanelEntry> {
        let (judul, sub) = match self.edit_mode {
            EditMode::PromptBody => {
                if self.editing_prompt.is_some() {
                    (
                        self.tr("Sunting isi prompt", "Edit prompt body"),
                        self.tr("simpan = versi baru", "saving creates a new version"),
                    )
                } else {
                    (
                        self.tr("Isi prompt baru", "New prompt body"),
                        self.tr(
                            "tulis atau tempel isi prompt, lalu simpan",
                            "write or paste the prompt, then save",
                        ),
                    )
                }
            }
            EditMode::AiResult => (
                self.tr("Hasil AI untuk kapsul", "AI result for capsule"),
                self.tr(
                    "tempelanmu sendiri, bukan otomatis",
                    "your own paste, not auto-captured",
                ),
            ),
            _ => (
                self.tr("Isi versi prompt", "Prompt version body"),
                self.tr("hanya lihat", "view only"),
            ),
        };
        let mut out = vec![PanelEntry::header(format!("{judul} — {sub}"))];
        if self.edit_mode == EditMode::PromptVersionView {
            let terkini = self
                .viewing_version
                .and_then(|(id, no)| {
                    self.prompts
                        .iter()
                        .find(|pr| pr.id == id)
                        .map(|pr| pr.current_no() == no)
                })
                .unwrap_or(false);
            out.push(PanelEntry::row(
                if terkini {
                    self.tr("Ini versi terkini", "This is the current version")
                        .to_string()
                } else {
                    self.tr(
                        "Pulihkan versi ini sebagai versi baru",
                        "Restore this version as a new version",
                    )
                    .to_string()
                },
                String::new(),
                if terkini {
                    PanelAction::None
                } else {
                    PanelAction::PulihkanVersi
                },
            ));
            out.push(PanelEntry::row(
                self.tr("Kembali", "Back").to_string(),
                self.tr("Esc", "Esc").to_string(),
                PanelAction::BatalEditMulti,
            ));
        } else {
            out.push(PanelEntry::row(
                self.tr("Simpan", "Save").to_string(),
                self.tr("Ctrl+Enter", "Ctrl+Enter").to_string(),
                PanelAction::SimpanEditMulti,
            ));
            out.push(PanelEntry::row(
                self.tr("Batal", "Cancel").to_string(),
                self.tr("Esc", "Esc").to_string(),
                PanelAction::BatalEditMulti,
            ));
        }
        out
    }

    /// Baris kontrol Panel AI di atas WebView layanan AI. WebView
    /// sendiri mengisi sisa panel di bawah baris-baris ini
    /// (ui::layout ai_rect).
    fn ai_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let url = self
            .ai_service
            .resolve_url(&self.ai_custom_url)
            .unwrap_or_else(|| {
                self.tr("URL kustom belum diisi", "custom URL not set yet")
                    .to_string()
            });
        vec![
            PanelEntry::row(
                self.tr("Kirim halaman ini ke AI", "Send this page to AI")
                    .to_string(),
                format!(
                    "{} {} {}",
                    self.tr("salin judul+URL+teks maks", "copies title+URL+text, max"),
                    prompt::KONTEKS_MAKS,
                    self.tr("karakter; tempel manual", "chars; paste manually")
                ),
                PanelAction::KirimKeAi,
            ),
            PanelEntry::row(
                self.tr("Simpan hasil sebagai kapsul", "Save result as capsule")
                    .to_string(),
                self.tr(
                    "tempel hasil AI + prompt + sumber",
                    "paste AI result + prompt + source",
                )
                .to_string(),
                PanelAction::SimpanHasilKapsul,
            ),
            PanelEntry::row(
                format!(
                    "{}: {}",
                    self.tr("Layanan", "Service"),
                    self.ai_service.name(en)
                ),
                format!(
                    "{url} · {}",
                    self.tr("klik untuk ganti layanan", "click to switch service")
                ),
                PanelAction::AiGantiLayanan,
            ),
            PanelEntry::row(
                self.tr("URL kustom layanan AI", "Custom AI service URL")
                    .to_string(),
                if self.ai_custom_url.trim().is_empty() {
                    self.tr(
                        "klik untuk mengisi URL sendiri",
                        "click to set your own URL",
                    )
                    .to_string()
                } else {
                    self.ai_custom_url.clone()
                },
                PanelAction::AiUrlKustom,
            ),
            PanelEntry::header(
                self.tr(
                    "Akunmu sendiri · sesi profil WebView2 sama",
                    "Your account · shared WebView2 profile session",
                )
                .to_string(),
            ),
            PanelEntry::header(
                self.tr(
                    "BYOK menyusul · tutup panel = controller ditutup",
                    "BYOK later · closing panel closes controller",
                )
                .to_string(),
            ),
        ]
    }

    /// Baris Kotak Prompt ruang aktif.
    fn prompt_entries(&self) -> Vec<PanelEntry> {
        let now = store::now_unix();
        let mut out = vec![PanelEntry::row(
            self.tr("Prompt baru", "New prompt").to_string(),
            self.tr(
                "klik, tulis judul, Enter, lalu isi prompt",
                "click, write a title, Enter, then the prompt body",
            )
            .to_string(),
            PanelAction::PromptBaru,
        )];
        let list: Vec<&Prompt> = self
            .prompts
            .iter()
            .filter(|pr| pr.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Kotak Prompt ruang ini", "Prompt box for this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada prompt", "No prompts yet").to_string(),
                self.tr(
                    "prompt tersimpan per ruang dengan riwayat versi",
                    "prompts are saved per space with version history",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for pr in list.iter().rev() {
            let terpilih = self.selected_prompt == Some(pr.id);
            let mut e = PanelEntry::row(
                format!("{} · v{}", pr.title, pr.current_no()),
                format!(
                    "{} · {}",
                    store::waktu_relatif(pr.current().map(|v| v.unix).unwrap_or(0), now),
                    prompt::truncate_chars(pr.body(), 90)
                ),
                PanelAction::PilihPrompt(pr.id),
            );
            e.deletable = true;
            if terpilih {
                e.kind = PanelKind::Current;
            }
            out.push(e);
        }
        if let Some(sel) = self.selected_prompt {
            if let Some(pr) = self
                .prompts
                .iter()
                .find(|pr| pr.id == sel && pr.ruang == self.active_ruang)
            {
                out.push(PanelEntry::header(format!(
                    "{}: {} (v{})",
                    self.tr("Prompt terpilih", "Selected prompt"),
                    pr.title,
                    pr.current_no()
                )));
                out.push(PanelEntry::row(
                    self.tr("Salin prompt ke clipboard", "Copy prompt to clipboard")
                        .to_string(),
                    self.tr("tempel di mana saja", "paste it anywhere")
                        .to_string(),
                    PanelAction::SalinPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr(
                        "Salin prompt + konteks halaman ini",
                        "Copy prompt + this page context",
                    )
                    .to_string(),
                    format!(
                        "{} {} {}",
                        self.tr("maks", "max"),
                        prompt::KONTEKS_MAKS,
                        self.tr(
                            "karakter; buka panel AI, tempel manual",
                            "chars; opens AI panel, paste manually"
                        )
                    ),
                    PanelAction::SalinPromptKonteks,
                ));
                out.push(PanelEntry::row(
                    self.tr("Sunting isi (versi baru)", "Edit body (new version)")
                        .to_string(),
                    self.tr(
                        "versi lama tetap di riwayat",
                        "old versions stay in history",
                    )
                    .to_string(),
                    PanelAction::SuntingPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr("Ganti judul", "Rename").to_string(),
                    pr.title.clone(),
                    PanelAction::JudulPrompt,
                ));
                out.push(PanelEntry::row(
                    self.tr("Simpan hasil sebagai kapsul", "Save result as capsule")
                        .to_string(),
                    self.tr(
                        "tempel hasil AI; prompt ini + sumber halaman aktif ikut",
                        "paste the AI result; this prompt + active page source included",
                    )
                    .to_string(),
                    PanelAction::SimpanHasilKapsul,
                ));
                out.push(PanelEntry::header(
                    self.tr("Riwayat versi", "Version history").to_string(),
                ));
                for v in pr.versions.iter().rev() {
                    let terkini = v.version == pr.current_no();
                    let mut e = PanelEntry::row(
                        format!(
                            "v{} · {}{}",
                            v.version,
                            store::waktu_relatif(v.unix, now),
                            if terkini {
                                self.tr(" · terkini", " · current")
                            } else {
                                ""
                            }
                        ),
                        prompt::truncate_chars(&v.body, 90),
                        PanelAction::LihatVersi(pr.id, v.version),
                    );
                    if terkini {
                        e.kind = PanelKind::Current;
                    }
                    out.push(e);
                }
            }
        }
        out
    }

    fn kapsul_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let now = store::now_unix();
        let mut out = vec![PanelEntry::row(
            self.tr("Buat kapsul dari teks terpilih", "Capsule selected text")
                .to_string(),
            self.tr(
                "tanpa teks terpilih: kapsul halaman (judul + URL)",
                "no selection: page capsule (title + URL)",
            )
            .to_string(),
            PanelAction::BuatKapsul,
        )];
        let list: Vec<&Kapsul> = self
            .kapsuls
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Kapsul ruang ini", "Capsules in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada kapsul", "No capsules yet").to_string(),
                self.tr(
                    "pilih teks di halaman, lalu buat kapsul",
                    "select text on a page, then make a capsule",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for k in list.iter().rev() {
            let label = if k.ai {
                format!(
                    "[AI] {}",
                    if k.prompt_title.trim().is_empty() {
                        self.tr("Hasil AI", "AI result").to_string()
                    } else {
                        k.prompt_title.clone()
                    }
                )
            } else if k.quote.trim().is_empty() {
                format!(
                    "{} ({})",
                    k.title,
                    self.tr("kapsul halaman", "page capsule")
                )
            } else {
                k.quote.clone()
            };
            let sub = if k.ai {
                format!(
                    "{} · {} · {}",
                    store::waktu_relatif(k.unix, now),
                    prompt::truncate_chars(k.result.trim(), 90),
                    if k.url.is_empty() {
                        self.tr("tanpa sumber halaman", "no page source")
                            .to_string()
                    } else {
                        k.url.clone()
                    }
                )
            } else {
                format!(
                    "{} · {} · {}",
                    store::waktu_relatif(k.unix, now),
                    k.title,
                    k.url
                )
            };
            let mut e = PanelEntry::row(label, sub, PanelAction::BukaKapsul(k.id));
            e.deletable = true;
            out.push(e);
        }
        let _ = en;
        out
    }

    fn klaim_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let mut out = vec![PanelEntry::row(
            self.tr("Tulis klaim baru", "Write a new claim").to_string(),
            self.tr(
                "klik, tulis klaim, Enter untuk menyimpan",
                "click, write the claim, Enter to save",
            )
            .to_string(),
            PanelAction::KlaimBaru,
        )];
        let list: Vec<&Klaim> = self
            .klaims
            .iter()
            .filter(|k| k.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Buku Klaim ruang ini", "Claims in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada klaim", "No claims yet").to_string(),
                String::new(),
                PanelAction::None,
            ));
        }
        for k in &list {
            let status = bukti::claim_status(k, &self.kapsuls);
            let terpilih = self.selected_klaim == Some(k.id);
            let mut e = PanelEntry::row(
                k.text.clone(),
                format!(
                    "{} · {} {} {}",
                    status.label(en),
                    k.kapsul_ids.len(),
                    self.tr("kapsul tertaut", "linked capsules"),
                    if terpilih {
                        self.tr("· terpilih", "· selected")
                    } else {
                        ""
                    }
                ),
                PanelAction::PilihKlaim(k.id),
            );
            e.deletable = true;
            if terpilih {
                e.kind = PanelKind::Current;
            }
            out.push(e);
        }
        if let Some(sel) = self.selected_klaim {
            if let Some(klaim) = self.klaims.iter().find(|k| k.id == sel) {
                out.push(PanelEntry::header(
                    self.tr(
                        "Tautkan kapsul ke klaim terpilih",
                        "Link capsules to selected claim",
                    )
                    .to_string(),
                ));
                let kaps: Vec<&Kapsul> = self
                    .kapsuls
                    .iter()
                    .filter(|k| k.ruang == self.active_ruang)
                    .collect();
                if kaps.is_empty() {
                    out.push(PanelEntry::row(
                        self.tr("Belum ada kapsul di ruang ini", "No capsules in this space")
                            .to_string(),
                        String::new(),
                        PanelAction::None,
                    ));
                }
                for k in kaps.iter().rev() {
                    let tertaut = klaim.kapsul_ids.contains(&k.id);
                    let label = if k.ai {
                        format!(
                            "[AI] {}",
                            if k.prompt_title.trim().is_empty() {
                                k.title.clone()
                            } else {
                                k.prompt_title.clone()
                            }
                        )
                    } else if k.quote.trim().is_empty() {
                        k.title.clone()
                    } else {
                        k.quote.clone()
                    };
                    out.push(PanelEntry::row(
                        format!("{} {}", if tertaut { "[x]" } else { "[ ]" }, label),
                        k.url.clone(),
                        PanelAction::TautKapsul(k.id),
                    ));
                }
            }
        }
        out
    }

    fn pantau_entries(&self) -> Vec<PanelEntry> {
        let now = store::now_unix();
        let aktif_url = self
            .tabs
            .get(self.active)
            .map(|t| t.url.clone())
            .unwrap_or_default();
        let sudah = self
            .pantaus
            .iter()
            .any(|p| p.ruang == self.active_ruang && p.url == aktif_url);
        let mut out = vec![
            PanelEntry::row(
                if sudah {
                    self.tr("Berhenti memantau halaman ini", "Stop watching this page")
                        .to_string()
                } else {
                    self.tr("Pantau halaman ini", "Watch this page").to_string()
                },
                aktif_url,
                PanelAction::TogglePantau,
            ),
            PanelEntry::row(
                self.tr("Cek semua pantauan sekarang", "Check all watches now")
                    .to_string(),
                self.tr(
                    "dicek satu per satu di latar, tab tidak diganggu",
                    "checked one by one in the background",
                )
                .to_string(),
                PanelAction::CekPantau,
            ),
        ];
        let list: Vec<&Pantau> = self
            .pantaus
            .iter()
            .filter(|p| p.ruang == self.active_ruang)
            .collect();
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Pantauan ruang ini", "Watches in this space"),
            list.len()
        )));
        if list.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada pantauan", "No watches yet").to_string(),
                self.tr(
                    "pantau harga/stok/syarat, Launara memberi tahu bila berubah",
                    "watch a price/stock/terms page for changes",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for p in list.iter().rev() {
            let sub = if p.changed {
                format!(
                    "{} {}: {} -> {}",
                    self.tr("berubah", "changed"),
                    store::waktu_relatif(p.changed_unix, now),
                    p.prev_snippet,
                    p.new_snippet
                )
            } else {
                format!(
                    "{} {} · {}",
                    self.tr("terakhir dicek", "last checked"),
                    store::waktu_relatif(p.last_check_unix, now),
                    p.url
                )
            };
            let mut e = PanelEntry::row(p.title.clone(), sub, PanelAction::BukaPantau(p.id));
            e.dot = p.changed;
            e.deletable = true;
            out.push(e);
        }
        out
    }

    fn izin_entries(&self) -> Vec<PanelEntry> {
        let en = self.language.is_en();
        let mut out = Vec::new();
        if let Some((_, _, domain, kind)) = &self.pending_permission {
            out.push(PanelEntry::header(
                self.tr("Permintaan izin menunggu", "Permission request waiting")
                    .to_string(),
            ));
            out.push(PanelEntry::row(
                format!("{} · {}", domain, bukti::permission_label(*kind, en)),
                self.tr(
                    "izin belum diberikan selama menunggu keputusanmu",
                    "not granted while waiting for your decision",
                )
                .to_string(),
                PanelAction::None,
            ));
            out.push(PanelEntry::row(
                self.tr("Izinkan dan ingat", "Allow and remember")
                    .to_string(),
                domain.clone(),
                PanelAction::IzinIzinkan,
            ));
            out.push(PanelEntry::row(
                self.tr("Tolak dan ingat", "Deny and remember").to_string(),
                domain.clone(),
                PanelAction::IzinTolak,
            ));
        }
        out.push(PanelEntry::header(format!(
            "{} ({})",
            self.tr("Keputusan izin tersimpan", "Saved permission decisions"),
            self.izins.len()
        )));
        if self.izins.is_empty() {
            out.push(PanelEntry::row(
                self.tr("Belum ada izin tercatat", "No permissions recorded yet")
                    .to_string(),
                self.tr(
                    "situs yang meminta kamera/mikrofon/lokasi akan muncul di sini",
                    "sites asking for camera/mic/location will appear here",
                )
                .to_string(),
                PanelAction::None,
            ));
        }
        for (i, izin) in self.izins.iter().enumerate() {
            let mut e = PanelEntry::row(
                format!(
                    "{} · {}",
                    izin.domain,
                    bukti::permission_label(izin.kind, en)
                ),
                format!(
                    "{} · {}",
                    if izin.allow {
                        self.tr("Diizinkan", "Allowed")
                    } else {
                        self.tr("Ditolak", "Denied")
                    },
                    self.tr(
                        "klik untuk membalik, x untuk mencabut",
                        "click to flip, x to revoke"
                    )
                ),
                PanelAction::IzinBalik(i),
            );
            e.deletable = true;
            out.push(e);
        }
        out
    }

    /// Baris-baris panel Jejak untuk tab aktif: tujuan, asal,
    /// silsilah (leluhur -> tab ini -> anak), lalu riwayat.
    fn jejak_entries(&self) -> Vec<PanelEntry> {
        let mut out = Vec::new();
        let Some(tab) = self.tabs.get(self.active) else {
            return out;
        };
        let now = store::now_unix();
        out.push(PanelEntry {
            label: "Tujuan".to_string(),
            sub: if tab.purpose.is_empty() {
                "klik untuk menulis tujuan tab ini".to_string()
            } else {
                tab.purpose.clone()
            },
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::Purpose,
            dot: false,
            deletable: false,
        });
        let asal_sub = if tab.parent != 0 && !tab.parent_title.is_empty() {
            format!("{} · {}", tab.parent_title, tab.parent_url)
        } else {
            format!("ruang {}", self.active_ruang_name())
        };
        out.push(PanelEntry {
            label: format!(
                "Asal: {} · {}",
                tab.origin.label(),
                store::waktu_relatif(tab.created_unix, now)
            ),
            sub: asal_sub,
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        let domain = settings::host_of(&tab.url);
        let dilindungi = self.active_whitelisted();
        out.push(PanelEntry {
            label: if dilindungi {
                "Jangan tidurkan situs ini: aktif".to_string()
            } else {
                "Jangan tidurkan situs ini".to_string()
            },
            sub: match &domain {
                Some(d) => format!(
                    "{d} · klik untuk {}",
                    if dilindungi {
                        "melepas"
                    } else {
                        "melindungi dari tidur otomatis"
                    }
                ),
                None => "halaman ini tidak punya domain".to_string(),
            },
            indent: 0,
            kind: PanelKind::Row,
            action: PanelAction::ToggleAwake,
            dot: false,
            deletable: false,
        });
        out.push(PanelEntry {
            label: "Silsilah".to_string(),
            sub: String::new(),
            indent: 0,
            kind: PanelKind::Header,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        // Leluhur dari akar ke induk langsung.
        let chain = store::ancestor_chain(tab.id, |cur| {
            self.record_snapshot(cur).map(|(_, _, _, parent)| parent)
        });
        let depth = chain.len() as i32;
        for (d, id) in chain.iter().enumerate() {
            let (title, url, _, _) = self.record_snapshot(*id).unwrap_or_default();
            let action = match self.tabs.iter().position(|t| t.id == *id) {
                Some(idx) => PanelAction::SwitchTab(idx),
                None => PanelAction::OpenChild { url: url.clone() },
            };
            out.push(PanelEntry {
                label: title,
                sub: url,
                indent: d as i32,
                kind: PanelKind::Row,
                action,
                dot: false,
                deletable: false,
            });
        }
        out.push(PanelEntry {
            label: format!("{} (tab ini)", tab.title),
            sub: tab.url.clone(),
            indent: depth,
            kind: PanelKind::Current,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        for (i, child) in self.tabs.iter().enumerate() {
            if child.parent == tab.id {
                out.push(PanelEntry {
                    label: child.title.clone(),
                    sub: child.url.clone(),
                    indent: depth + 1,
                    kind: PanelKind::Row,
                    action: PanelAction::SwitchTab(i),
                    dot: false,
                    deletable: false,
                });
            }
        }
        out.push(PanelEntry {
            label: "Riwayat tab ini".to_string(),
            sub: String::new(),
            indent: 0,
            kind: PanelKind::Header,
            action: PanelAction::None,
            dot: false,
            deletable: false,
        });
        if tab.history.is_empty() {
            out.push(PanelEntry {
                label: "Belum ada riwayat".to_string(),
                sub: String::new(),
                indent: 0,
                kind: PanelKind::Row,
                action: PanelAction::None,
                dot: false,
                deletable: false,
            });
        }
        for h in tab.history.iter().rev().take(15) {
            out.push(PanelEntry {
                label: if h.title.is_empty() {
                    h.url.clone()
                } else {
                    h.title.clone()
                },
                sub: format!("{} · {}", store::waktu_relatif(h.unix, now), h.url),
                indent: 0,
                kind: PanelKind::Row,
                action: PanelAction::OpenChild { url: h.url.clone() },
                dot: false,
                deletable: false,
            });
        }
        out
    }

    // --- Fase 2: Kapsul / Klaim / Pantau / Izin ---
}
