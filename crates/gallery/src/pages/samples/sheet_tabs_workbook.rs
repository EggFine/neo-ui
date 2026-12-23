v_flex().w_full().h(rems(5.)).justify_end().child({
    let view = cx.weak_entity();
    let (select, renaming, rename, reorder, delete, add, on_menu) = (
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view,
    );
    SheetTabs::new("workbook")
        .tabs(self.sheets.iter().map(|(key, name, colour)| {
            SheetTab::new(*key, name.clone()).colour(colour.map(neo_look::picked))
        }))
        .active(self.sheet_active)
        .renaming(self.sheet_renaming)
        .on_select(move |key, _, cx| {
            select
                .update(cx, |this, cx| {
                    this.sheet_active = key;
                    cx.notify();
                })
                .ok();
        })
        .on_renaming_change(move |key, _, cx| {
            renaming
                .update(cx, |this, cx| {
                    this.sheet_renaming = key;
                    cx.notify();
                })
                .ok();
        })
        .on_rename(move |key, name, _, cx| {
            rename
                .update(cx, |this, cx| {
                    // Excel's rules for a sheet's name.
                    let name = name.trim();
                    if name.is_empty()
                        || name.chars().count() > 31
                        || name.contains([':', '\\', '/', '?', '*', '[', ']'])
                    {
                        return Err(say!("sample_text.sheet_tabs_workbook.bad_name").into());
                    }
                    let taken = this.sheets.iter().any(|(other, kept, _)| {
                        *other != key && kept.to_lowercase() == name.to_lowercase()
                    });
                    if taken {
                        return Err(say!("sample_text.sheet_tabs_workbook.taken").into());
                    }
                    if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                        sheet.1 = name.to_owned().into();
                    }
                    cx.notify();
                    Ok(())
                })
                .unwrap_or(Ok(()))
        })
        .on_reorder(move |key, before, _, cx| {
            reorder
                .update(cx, |this, cx| {
                    let Some(from) = this.sheets.iter().position(|sheet| sheet.0 == key) else {
                        return;
                    };
                    let sheet = this.sheets.remove(from);
                    let to = before
                        .and_then(|before| this.sheets.iter().position(|kept| kept.0 == before))
                        .unwrap_or(this.sheets.len());
                    this.sheets.insert(to, sheet);
                    cx.notify();
                })
                .ok();
        })
        .on_delete(move |key, _, cx| {
            delete
                .update(cx, |this, cx| {
                    // A workbook keeps one sheet at least.
                    if this.sheets.len() > 1 {
                        this.sheets.retain(|sheet| sheet.0 != key);
                        if this.sheet_active == key {
                            this.sheet_active = this.sheets[0].0;
                        }
                        cx.notify();
                    }
                })
                .ok();
        })
        .on_add(move |_, cx| {
            add.update(cx, |this, cx| {
                this.sheets_made += 1;
                let key = this.sheets_made;
                this.sheets.push((key, format!("Sheet{key}").into(), None));
                this.sheet_active = key;
                cx.notify();
            })
            .ok();
        })
        .context_menu(move |key, menu, _, _| {
            let (rename, colour, clear) = (on_menu.clone(), on_menu.clone(), on_menu.clone());
            menu.item(MenuItem::new(say!("sample_text.sheet_tabs_workbook.rename")).on_click(move |_, _, cx| {
                rename
                    .update(cx, |this, cx| {
                        this.sheet_renaming = Some(key);
                        cx.notify();
                    })
                    .ok();
            }))
            .separator()
            .item(MenuItem::new(say!("sample_text.sheet_tabs_workbook.green")).on_click(move |_, _, cx| {
                colour
                    .update(cx, |this, cx| {
                        if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                            sheet.2 = Some(neo_look::standard_colours()[5]);
                        }
                        cx.notify();
                    })
                    .ok();
            }))
            .item(MenuItem::new(say!("sample_text.sheet_tabs_workbook.no_colour")).on_click(move |_, _, cx| {
                clear
                    .update(cx, |this, cx| {
                        if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                            sheet.2 = None;
                        }
                        cx.notify();
                    })
                    .ok();
            }))
        })
})
