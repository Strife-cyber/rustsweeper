// Interface TUI principale avec ratatui

use std::io::{self, stdout, Stdout};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame, Terminal,
};
use humansize::{format_size, DECIMAL};
use crate::ui::App;

/// Lance l'interface utilisateur TUI
pub fn run_ui(app: &mut App) -> io::Result<()> {
    // Configuration du terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Scan initial
    if app.mode == crate::ui::AppMode::Scanning {
        draw_scanning(&mut terminal, app)?;
        let entries = crate::scanner::scan_dir(&app.path);
        let analysis = crate::analyzer::analyze_files(&entries, &app.config);
        app.set_analysis(entries, analysis);
    }

    // Boucle principale de l'UI
    loop {
        terminal.draw(|f| render(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if handle_input(key.code, app) {
                    break;
                }
            }
        }

        if app.mode == crate::ui::AppMode::Quitting {
            break;
        }
    }

    // Restauration du terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

/// Affiche l'écran de scan en cours
fn draw_scanning(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &App) -> io::Result<()> {
    terminal.draw(|f| {
        let size = f.area();
        let block = Block::default()
            .title("Scan en cours...")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow));
        let inner_area = block.inner(size);
        f.render_widget(&block, size);
        
        let text = vec![
            Line::from(format!("Analyse du répertoire: {}", app.path.display())),
            Line::from(""),
            Line::from("Veuillez patienter..."),
        ];
        let paragraph = Paragraph::new(text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true });
        f.render_widget(paragraph, inner_area);
    })?;
    Ok(())
}

/// Rend le frame principal
fn render(f: &mut Frame, app: &App) {
    match app.mode {
        crate::ui::AppMode::Viewing | crate::ui::AppMode::Selecting => {
            render_main_view(f, app);
        }
        crate::ui::AppMode::Confirming => {
            render_confirmation(f, app);
        }
        crate::ui::AppMode::Cleaning => {
            render_cleaning(f, app);
        }
        _ => {}
    }
}

/// Rend la vue principale avec les statistiques
fn render_main_view(f: &mut Frame, app: &App) {
    let size = f.area();
    
    // Layout principal
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(10),    // Contenu principal
            Constraint::Length(3),  // Footer avec instructions
        ])
        .split(size);

    // Header
    let header_text = vec![
        Line::from(vec![
            Span::styled("RustSweep", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" - "),
            Span::raw(app.path.display().to_string()),
        ]),
    ];
    let header = Paragraph::new(header_text)
        .block(Block::default().borders(Borders::BOTTOM).style(Style::default().fg(Color::Blue)))
        .alignment(Alignment::Left);
    f.render_widget(header, chunks[0]);

    // Contenu principal
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // Panel gauche: Statistiques générales
    render_stats_panel(f, app, main_chunks[0]);

    // Panel droit: Liste des catégories
    render_categories_panel(f, app, main_chunks[1]);

    // Footer avec instructions
    render_footer(f, app, chunks[2]);
}

/// Rend le panel des statistiques générales
fn render_stats_panel(f: &mut Frame, app: &App, area: Rect) {
    let analysis = app.analysis.as_ref().unwrap();
    
    let total_size_formatted = format_size(analysis.total_size, DECIMAL);
    
    let text = vec![
        Line::from(vec![
            Span::styled("Statistiques", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Total fichiers: "),
            Span::styled(format!("{}", analysis.total_files), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Taille totale: "),
            Span::styled(format!("{}", total_size_formatted), Style::default().fg(Color::Green)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Catégories", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
    ];

    let stats_block = Block::default()
        .title(" Statistiques ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));
    
    let mut items = text;
    
    // Ajouter les catégories avec leurs stats
    for category in &app.categories {
            if let Some(stats) = analysis.by_category.get(category) {
            let size_formatted = format_size(stats.total_size, DECIMAL);
            let mut line = Line::from(vec![
                Span::raw("  "),
                Span::styled(
                    format!("{}: ", category),
                    Style::default().fg(Color::Cyan),
                ),
            ]);
            
            if app.is_category_selected(category) {
                line.spans.push(Span::styled("✓ ", Style::default().fg(Color::Green)));
            }
            
            line.spans.push(Span::raw(format!("{} fichiers, {}", stats.file_count, size_formatted)));
            items.push(line);
        }
    }

    let paragraph = Paragraph::new(items)
        .block(stats_block)
        .wrap(Wrap { trim: true });
    f.render_widget(paragraph, area);
}

/// Rend le panel de liste des catégories
fn render_categories_panel(f: &mut Frame, app: &App, area: Rect) {
    let analysis = app.analysis.as_ref().unwrap();
    
    let items: Vec<ListItem> = app.categories
        .iter()
        .enumerate()
        .map(|(i, category)| {
            let stats = analysis.by_category.get(category).unwrap();
            let size_formatted = format_size(stats.total_size, DECIMAL);
            
            let mut line = vec![Span::raw("  ")];
            
            if app.is_category_selected(category) {
                line.push(Span::styled("✓ ", Style::default().fg(Color::Green)));
            } else {
                line.push(Span::raw("  "));
            }
            
            if i == app.selected_category {
                line.push(Span::styled(
                    format!("{}", category),
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD | Modifier::REVERSED),
                ));
            } else {
                line.push(Span::styled(
                    format!("{}", category),
                    Style::default().fg(Color::White),
                ));
            }
            
            line.push(Span::raw(format!(" - {} fichiers ({})", stats.file_count, size_formatted)));
            
            ListItem::new(Line::from(line))
        })
        .collect();

    let mut list_state = ratatui::widgets::ListState::default();
    list_state.select(Some(app.selected_category));
    
    let list = List::new(items)
        .block(
            Block::default()
                .title(" Catégories ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::White)),
        )
        .highlight_style(Style::default().bg(Color::DarkGray));
    
    f.render_stateful_widget(list, area, &mut list_state);
}

/// Rend le footer avec les instructions
fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let instructions = if app.mode == crate::ui::AppMode::Selecting {
        vec![
            Line::from(vec![
                Span::styled("↑↓", Style::default().fg(Color::Yellow)),
                Span::raw(" Navigation  "),
                Span::styled("Space", Style::default().fg(Color::Yellow)),
                Span::raw(" Sélectionner  "),
                Span::styled("A", Style::default().fg(Color::Yellow)),
                Span::raw(" Tout sélectionner  "),
                Span::styled("D", Style::default().fg(Color::Yellow)),
                Span::raw(" Tout désélectionner  "),
                Span::styled("C", Style::default().fg(Color::Yellow)),
                Span::raw(" Nettoyer  "),
                Span::styled("Q", Style::default().fg(Color::Yellow)),
                Span::raw(" Quitter"),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("S", Style::default().fg(Color::Yellow)),
                Span::raw(" Mode sélection  "),
                Span::styled("T", Style::default().fg(Color::Yellow)),
                Span::raw(" Toggle quarantaine  "),
                Span::styled("Q", Style::default().fg(Color::Yellow)),
                Span::raw(" Quitter"),
            ]),
        ]
    };
    
    let footer = Paragraph::new(instructions)
        .block(Block::default().borders(Borders::TOP))
        .alignment(Alignment::Center);
    f.render_widget(footer, area);
}

/// Rend l'écran de confirmation
fn render_confirmation(f: &mut Frame, app: &App) {
    let size = f.area();
    
    let files_to_clean = app.get_files_to_clean();
    let mode_text = if app.quarantine_mode { "déplacer vers la quarantaine" } else { "supprimer" };
    
    let text = vec![
        Line::from(vec![
            Span::styled("Confirmation", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(format!("Êtes-vous sûr de vouloir {} {} fichiers ?", mode_text, files_to_clean.len())),
        Line::from(""),
        Line::from("Catégories sélectionnées:"),
    ];
    
    let mut items = text;
    for category in &app.selected_for_clean {
        items.push(Line::from(format!("  - {}", category)));
    }
    items.push(Line::from(""));
    items.push(Line::from(vec![
        Span::styled("Y", Style::default().fg(Color::Green)),
        Span::raw(" Confirmer  "),
        Span::styled("N", Style::default().fg(Color::Red)),
        Span::raw(" Annuler"),
    ]));
    
    let block = Block::default()
        .title(" Confirmation ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));
    
    let paragraph = Paragraph::new(items)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    
    let area = centered_rect(60, 30, size);
    f.render_widget(paragraph, area);
}

/// Rend l'écran de nettoyage en cours
fn render_cleaning(f: &mut Frame, _app: &App) {
    let size = f.area();
    let block = Block::default()
        .title(" Nettoyage en cours... ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(block, size);
    
    let text = vec![
        Line::from("Nettoyage des fichiers..."),
        Line::from(""),
        Line::from("Veuillez patienter..."),
    ];
    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(paragraph, size);
}

/// Calcule un rectangle centré
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// Gère les entrées utilisateur
fn handle_input(key: KeyCode, app: &mut App) -> bool {
    match app.mode {
        crate::ui::AppMode::Viewing => {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.mode = crate::ui::AppMode::Quitting;
                    return true;
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    app.mode = crate::ui::AppMode::Selecting;
                }
                KeyCode::Char('t') | KeyCode::Char('T') => {
                    app.quarantine_mode = !app.quarantine_mode;
                }
                _ => {}
            }
        }
        crate::ui::AppMode::Selecting => {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.mode = crate::ui::AppMode::Quitting;
                    return true;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    app.move_up();
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    app.move_down();
                }
                KeyCode::Char(' ') => {
                    app.toggle_category();
                }
                KeyCode::Char('a') | KeyCode::Char('A') => {
                    app.select_all();
                }
                KeyCode::Char('d') | KeyCode::Char('D') => {
                    app.deselect_all();
                }
                KeyCode::Char('c') | KeyCode::Char('C') => {
                    if !app.get_files_to_clean().is_empty() {
                        app.mode = crate::ui::AppMode::Confirming;
                    }
                }
                KeyCode::Char('t') | KeyCode::Char('T') => {
                    app.quarantine_mode = !app.quarantine_mode;
                }
                _ => {}
            }
        }
        crate::ui::AppMode::Confirming => {
            match key {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    app.mode = crate::ui::AppMode::Cleaning;
                    perform_cleaning(app);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    app.mode = crate::ui::AppMode::Selecting;
                }
                _ => {}
            }
        }
        crate::ui::AppMode::Cleaning => {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.mode = crate::ui::AppMode::Quitting;
                    return true;
                }
                _ => {}
            }
        }
        _ => {}
    }
    false
}

/// Effectue le nettoyage des fichiers
fn perform_cleaning(app: &mut App) {
    let files_to_clean = app.get_files_to_clean();
    crate::cleaner::clean_files(&files_to_clean, false, app.quarantine_mode, &app.config);
    app.set_success(format!("{} fichiers nettoyés avec succès", files_to_clean.len()));
    app.mode = crate::ui::AppMode::Viewing;
    app.selected_for_clean.clear();
}

