// État de l'application TUI

use std::path::PathBuf;
use crate::analyzer::{AnalysisResult, CategoryStats};
use crate::scanner::FileEntry;
use crate::config::Config;

/// État de l'application UI
pub struct App {
    /// Chemin du répertoire analysé
    pub path: PathBuf,
    /// Configuration chargée
    pub config: Config,
    /// Résultats de l'analyse
    pub analysis: Option<AnalysisResult>,
    /// Liste des catégories disponibles
    pub categories: Vec<String>,
    /// Index de la catégorie sélectionnée
    pub selected_category: usize,
    /// Fichiers scannés
    pub entries: Vec<FileEntry>,
    /// Catégories sélectionnées pour nettoyage
    pub selected_for_clean: Vec<String>,
    /// Mode quarantaine
    pub quarantine_mode: bool,
    /// Mode actuel de l'UI
    pub mode: AppMode,
    /// Message d'erreur à afficher
    pub error_message: Option<String>,
    /// Message de succès à afficher
    pub success_message: Option<String>,
}

/// Modes de l'application
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    /// Scan en cours
    Scanning,
    /// Affichage des statistiques
    Viewing,
    /// Sélection de catégories pour nettoyage
    Selecting,
    /// Confirmation avant nettoyage
    Confirming,
    /// Nettoyage en cours
    Cleaning,
    /// Quitter l'application
    Quitting,
}

impl App {
    /// Crée une nouvelle instance de l'application
    pub fn new(path: PathBuf, config: Config) -> Self {
        Self {
            path,
            config,
            analysis: None,
            categories: Vec::new(),
            selected_category: 0,
            entries: Vec::new(),
            selected_for_clean: Vec::new(),
            quarantine_mode: false,
            mode: AppMode::Scanning,
            error_message: None,
            success_message: None,
        }
    }

    /// Initialise l'analyse après le scan
    pub fn set_analysis(&mut self, entries: Vec<FileEntry>, analysis: AnalysisResult) {
        self.entries = entries;
        self.analysis = Some(analysis.clone());
        
        // Trier les catégories par taille décroissante
        let mut cat_vec: Vec<(String, CategoryStats)> = 
            analysis.by_category.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
        cat_vec.sort_by(|a, b| b.1.total_size.cmp(&a.1.total_size));
        
        self.categories = cat_vec.iter().map(|(k, _)| k.clone()).collect();
        self.mode = AppMode::Viewing;
    }

    /// Bascule la sélection d'une catégorie
    pub fn toggle_category(&mut self) {
        if let Some(category) = self.categories.get(self.selected_category) {
            if self.selected_for_clean.contains(category) {
                self.selected_for_clean.retain(|c| c != category);
            } else {
                self.selected_for_clean.push(category.clone());
            }
        }
    }

    /// Sélectionne toutes les catégories
    pub fn select_all(&mut self) {
        self.selected_for_clean = self.categories.clone();
    }

    /// Désélectionne toutes les catégories
    pub fn deselect_all(&mut self) {
        self.selected_for_clean.clear();
    }

    /// Obtient les fichiers à nettoyer selon la sélection
    pub fn get_files_to_clean(&self) -> Vec<FileEntry> {
        if self.selected_for_clean.is_empty() {
            return self.entries.clone();
        }
        
        self.entries.iter()
            .filter(|e| {
                if e.is_dir {
                    return false;
                }
                let category = crate::analyzer::categorize_file(&e.path, &self.config);
                self.selected_for_clean.contains(&category)
            })
            .cloned()
            .collect()
    }

    /// Vérifie si une catégorie est sélectionnée
    pub fn is_category_selected(&self, category: &str) -> bool {
        self.selected_for_clean.contains(&category.to_string())
    }

    /// Déplace la sélection vers le haut
    pub fn move_up(&mut self) {
        if self.selected_category > 0 {
            self.selected_category -= 1;
        }
    }

    /// Déplace la sélection vers le bas
    pub fn move_down(&mut self) {
        if self.selected_category < self.categories.len().saturating_sub(1) {
            self.selected_category += 1;
        }
    }

    /// Définit un message d'erreur
    pub fn set_error(&mut self, message: String) {
        self.error_message = Some(message);
    }

    /// Définit un message de succès
    pub fn set_success(&mut self, message: String) {
        self.success_message = Some(message);
    }
}

