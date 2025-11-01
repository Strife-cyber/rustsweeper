# RustSweep

RustSweep est un outil CLI écrit en Rust pour analyser et nettoyer des répertoires en catégorisant les fichiers par extension. Il permet de scanner récursivement un dossier, d'analyser la répartition des fichiers par catégorie, et de supprimer ou déplacer des fichiers de manière sécurisée.

## Fonctionnalités

- 📁 **Scan récursif** : Parcourt récursivement les répertoires avec parallélisation (Rayon)
- 📊 **Analyse par catégorie** : Catégorise les fichiers par extension (Documents, Images, Vidéos, Audio, Archives, Code, etc.)
- 📈 **Statistiques** : Affiche le nombre de fichiers et la taille totale par catégorie
- 🧹 **Nettoyage sécurisé** : Suppression ou déplacement de fichiers avec options de sécurité
  - Mode dry-run (simulation sans suppression)
  - Filtrage par catégorie
  - Mode quarantaine (déplacement au lieu de suppression)

## Installation

### Prérequis

- Rust 1.70+ (édition 2024)

### Build depuis les sources

```bash
git clone <repository-url>
cd rustsweep
cargo build --release
```

L'exécutable se trouvera dans `target/release/rustsweep.exe` (Windows) ou `target/release/rustsweep` (Linux/macOS).

## Configuration

Le projet utilise un fichier de configuration JSON (`categories.json` par défaut) pour définir les catégories de fichiers et le chemin de quarantaine.

Exemple de configuration :

```json
{
  "quarantine": "D:/quarantine",
  "categories": {
    "Documents": [".txt", ".pdf", ".docx", ".xls"],
    "Images": [".png", ".jpg", ".jpeg", ".gif"],
    "Videos": [".mp4", ".mkv", ".avi"],
    "Audio": [".mp3", ".wav", ".flac"],
    "Archives": [".zip", ".tar", ".gz", ".rar"],
    "Code": [".rs", ".js", ".ts", ".py", ".cpp", ".c", ".dart"]
  }
}
```

Les fichiers qui ne correspondent à aucune catégorie seront classés dans "Others".

## Utilisation

### Analyse d'un répertoire

Pour analyser un répertoire et afficher les statistiques :

```bash
rustsweep <chemin> analyze
```

Exemple :

```bash
rustsweep C:\Users\Documents analyze
```

Résultat :

```
Analysis Summary
Total files: 1234
Total size: 1250.45 MB
By category:
  - Documents: 456 files, 234.12 MB
  - Images: 234 files, 456.78 MB
  - Videos: 123 files, 500.12 MB
  ...
```

### Nettoyage de fichiers

#### Mode dry-run (simulation)

Pour voir ce qui sera supprimé sans effectuer la suppression :

```bash
rustsweep <chemin> clean --dry-run
```

#### Suppression réelle

Pour supprimer les fichiers :

```bash
rustsweep <chemin> clean
```

#### Filtrer par catégorie

Pour ne supprimer que les fichiers d'une catégorie spécifique :

```bash
rustsweep <chemin> clean --category Images
```

#### Mode quarantaine

Pour déplacer les fichiers vers le dossier de quarantaine au lieu de les supprimer :

```bash
rustsweep <chemin> clean --quarantine
```

#### Options combinées

```bash
# Dry-run pour une catégorie spécifique
rustsweep <chemin> clean --category Archives --dry-run

# Quarantaine pour une catégorie spécifique
rustsweep <chemin> clean --category Videos --quarantine
```

### Interface utilisateur interactive (UI)

Pour lancer l'interface utilisateur interactive avec navigation et sélection visuelle :

```bash
rustsweep <chemin> ui
```

L'interface TUI propose :
- 📊 **Vue des statistiques** : Affichage des catégories et de leurs statistiques
- 🎯 **Navigation au clavier** : Déplacement avec les flèches ou `j`/`k`
- ✅ **Sélection interactive** : Sélectionner/désélectionner des catégories avec `Space`
- 🧹 **Nettoyage guidé** : Confirmation avant suppression avec vue détaillée

#### Contrôles de l'interface :

**Mode visualisation :**
- `S` : Passer en mode sélection
- `T` : Activer/désactiver le mode quarantaine
- `Q` / `Esc` : Quitter

**Mode sélection :**
- `↑` / `↓` ou `j` / `k` : Naviguer dans les catégories
- `Space` : Sélectionner/désélectionner la catégorie courante
- `A` : Sélectionner toutes les catégories
- `D` : Désélectionner toutes les catégories
- `C` : Confirmer le nettoyage (ouvre la confirmation)
- `T` : Activer/désactiver le mode quarantaine
- `Q` / `Esc` : Quitter

**Mode confirmation :**
- `Y` : Confirmer le nettoyage
- `N` / `Esc` : Annuler et retourner à la sélection

### Utiliser un fichier de configuration personnalisé

```bash
rustsweep <chemin> --config mon_config.json analyze
```

## Options de ligne de commande

```
rustsweep <PATH> [OPTIONS] <COMMAND>

Arguments:
  <PATH>  Chemin du répertoire à scanner

Options:
  -c, --config <CONFIG>  Chemin vers le fichier de configuration JSON [default: categories.json]

Commands:
  analyze              Analyser et afficher un résumé
  clean                Supprimer les fichiers
    --dry-run          Mode simulation (pas de suppression)
    --category <CAT>   Filtrer par catégorie
    --quarantine       Déplacer vers la quarantaine au lieu de supprimer
  ui                   Lancer l'interface utilisateur interactive (TUI)
```

## Tests

Pour exécuter les tests :

```bash
cargo test
```

## Structure du projet

```
rustsweep/
├── src/
│   ├── main.rs        # Point d'entrée et CLI
│   ├── scanner.rs     # Scan récursif parallèle
│   ├── analyzer.rs    # Catégorisation et analyse
│   ├── cleaner.rs     # Suppression et quarantaine
│   ├── config.rs      # Chargement de la configuration
│   ├── utils.rs       # Utilitaires
│   └── ui/            # Interface utilisateur TUI
│       ├── mod.rs     # Module UI
│       ├── app.rs     # État de l'application
│       └── ui.rs      # Rendu et gestion des événements
├── categories.json    # Fichier de configuration
├── Cargo.toml         # Dépendances
└── README.md          # Ce fichier
```

## Dépendances principales

- `walkdir` : Parcours récursif des répertoires
- `rayon` : Parallélisation du scan
- `clap` : Gestion de la ligne de commande
- `serde` / `serde_json` : Parsing de la configuration JSON
- `humansize` : Formatage des tailles de fichiers
- `ratatui` : Framework TUI (Terminal User Interface)
- `crossterm` : Manipulation cross-platform du terminal

## Licence

[À définir]

## Contribution

Les contributions sont les bienvenues ! N'hésitez pas à ouvrir une issue ou une pull request.

