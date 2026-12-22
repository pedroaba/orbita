//! Presentation metadata; authentication remains in the OneDrive service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Provider {
    OneDrive,
    GoogleDrive,
    Dropbox,
}
impl Provider {
    pub const ALL: [Self; 3] = [Self::OneDrive, Self::GoogleDrive, Self::Dropbox];
    pub fn logo(self) -> &'static str {
        match self {
            Self::OneDrive => "provider-icons/onedrive.svg",
            Self::GoogleDrive => "provider-icons/google-drive.png",
            Self::Dropbox => "provider-icons/dropbox.svg",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::OneDrive => "OneDrive",
            Self::GoogleDrive => "Google Drive",
            Self::Dropbox => "Dropbox",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Section {
    #[default]
    All,
    Recent,
    Favorites,
    OneDrive,
    Trash,
    Providers,
}
impl Section {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos os arquivos",
            Self::Recent => "Recentes",
            Self::Favorites => "Favoritos",
            Self::OneDrive => "OneDrive",
            Self::Trash => "Lixeira",
            Self::Providers => "Provedores",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::All => "grid.svg",
            Self::Recent => "clock.svg",
            Self::Favorites => "star.svg",
            Self::OneDrive => "cloud.svg",
            Self::Trash => "delete.svg",
            Self::Providers => "settings.svg",
        }
    }
}
#[derive(Clone)]
pub(super) struct Item {
    pub id: u64,
    pub name: String,
    pub provider: Provider,
    pub parent: Option<u64>,
    /// ISO date, suitable for stable sorting without parsing locale strings.
    pub modified: String,
    pub bytes: u64,
    pub directory: bool,
    pub favorite: bool,
}
impl Item {
    pub fn size(&self) -> String {
        if self.directory {
            "—".into()
        } else if self.bytes >= 1_048_576 {
            format!("{:.1} MB", self.bytes as f64 / 1_048_576.)
        } else if self.bytes >= 1024 {
            format!("{:.1} KB", self.bytes as f64 / 1024.)
        } else {
            format!("{} B", self.bytes)
        }
    }
    pub fn date(&self) -> String {
        let date = self.modified.split('T').next().unwrap_or(&self.modified);
        let parts: Vec<_> = date.split('-').collect();
        if let [year, month, day] = parts.as_slice() {
            format!("{day}/{month}/{year}")
        } else {
            self.modified.clone()
        }
    }
    pub fn detailed_date(&self) -> String {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if let Ok(timestamp) = self.modified.parse::<jiff::Timestamp>() {
            return timestamp
                .to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%d/%m/%Y, %H:%M")
                .to_string();
        }
        self.date()
    }
    pub fn kind(&self) -> String {
        if self.directory {
            "Pasta".into()
        } else {
            self.name
                .rsplit_once('.')
                .map(|(_, ext)| ext.to_uppercase())
                .unwrap_or_else(|| "Arquivo".into())
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ItemType {
    #[default]
    All,
    Folders,
    Files,
}
impl ItemType {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Folders => "Pastas",
            Self::Files => "Arquivos",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SortOrder {
    #[default]
    NameAscending,
    NameDescending,
    ModifiedNewest,
    ModifiedOldest,
}
impl SortOrder {
    pub const ALL: [Self; 4] = [
        Self::NameAscending,
        Self::NameDescending,
        Self::ModifiedNewest,
        Self::ModifiedOldest,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::NameAscending => "Nome · A a Z",
            Self::NameDescending => "Nome · Z a A",
            Self::ModifiedNewest => "Modificado em · mais recentes",
            Self::ModifiedOldest => "Modificado em · mais antigos",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Filters {
    pub kind: ItemType,
    pub provider: Option<Provider>,
    pub sort: SortOrder,
    pub current_section_only: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Scenario {
    #[default]
    Ready,
    Loading,
    Error,
    Empty,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dialog {
    Search,
    Filters,
    Folder,
    Notice,
}
#[derive(Default)]
pub(super) struct Explorer {
    pub demo: bool,
    pub items: Vec<Item>,
    pub section: Section,
    pub folder: Option<u64>,
    pub selected: Option<u64>,
    pub query: String,
    pub filters: Filters,
    pub cards: bool,
    pub scenario: Scenario,
}
impl Explorer {
    pub fn reset(&mut self, demo: bool) {
        let cards = self.cards;
        *self = Self {
            demo,
            cards,
            items: if demo {
                super::catalog::demo_items()
            } else {
                Vec::new()
            },
            ..Self::default()
        };
    }
    pub fn navigate(&mut self, section: Section) {
        self.section = section;
        if section == Section::Recent {
            self.filters.sort = SortOrder::ModifiedNewest;
        }
        self.folder = None;
        self.selected = None;
        self.query.clear();
        self.filters = Filters {
            sort: self.filters.sort,
            ..Filters::default()
        };
        self.scenario = Scenario::Ready;
    }
    pub fn selected_item(&self) -> Option<&Item> {
        self.items
            .iter()
            .find(|item| Some(item.id) == self.selected)
    }
    pub fn folder_item(&self) -> Option<&Item> {
        self.items.iter().find(|item| Some(item.id) == self.folder)
    }
    pub fn open(&mut self, id: u64) {
        if let Some(item) = self.items.iter().find(|item| item.id == id) {
            if item.directory {
                if matches!(self.section, Section::Recent | Section::Favorites) {
                    self.section = Section::All;
                }
                self.folder = Some(id);
                self.query.clear();
                self.filters = Filters {
                    sort: self.filters.sort,
                    ..Filters::default()
                };
                self.selected = None;
            } else {
                self.selected = Some(id);
            }
        }
    }
    pub fn ancestors(&self, folder: Option<u64>) -> Vec<(u64, String)> {
        let mut path = Vec::new();
        let mut current = folder;
        while let Some(item) = self.items.iter().find(|item| Some(item.id) == current) {
            if path.iter().any(|(id, _)| *id == item.id) {
                break;
            }
            path.push((item.id, item.name.clone()));
            current = item.parent;
        }
        path.reverse();
        path
    }
    pub fn location(&self, item: &Item) -> String {
        let mut path = vec![item.provider.label().to_owned()];
        path.extend(
            self.ancestors(item.parent)
                .into_iter()
                .map(|(_, name)| name),
        );
        path.join(" / ")
    }
    pub fn results(&self) -> Vec<Item> {
        if (self.scenario != Scenario::Ready
            && !(self.demo && self.cards && self.scenario == Scenario::Loading))
            || self.section == Section::Trash
        {
            return Vec::new();
        }
        let query = self.query.trim().to_lowercase();
        let mut items: Vec<_> = self
            .items
            .iter()
            .filter(|item| {
                let scope = (!query.is_empty() && !self.filters.current_section_only)
                    || matches!(self.section, Section::Recent | Section::Favorites)
                    || item.parent == self.folder;
                scope
                    && (self.section != Section::Favorites || item.favorite)
                    && (self.section != Section::OneDrive || item.provider == Provider::OneDrive)
                    && (self.filters.kind == ItemType::All
                        || item.directory == (self.filters.kind == ItemType::Folders))
                    && self
                        .filters
                        .provider
                        .is_none_or(|provider| item.provider == provider)
                    && item.name.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();
        items.sort_by(|a, b| {
            b.directory
                .cmp(&a.directory)
                .then_with(|| match self.filters.sort {
                    SortOrder::ModifiedNewest => b.modified.cmp(&a.modified),
                    SortOrder::ModifiedOldest => a.modified.cmp(&b.modified),
                    SortOrder::NameDescending => b.name.to_lowercase().cmp(&a.name.to_lowercase()),
                    SortOrder::NameAscending => std::cmp::Ordering::Equal,
                })
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        items
    }
    pub fn create_folder(&mut self, name: &str) -> Result<(), String> {
        if !self.demo {
            return Err("A criação de pastas está disponível apenas na demonstração.".into());
        }
        let name = name.trim();
        if name.is_empty() {
            return Err("Digite um nome para a pasta.".into());
        }
        if name.chars().any(|c| c.is_control() || "/\\".contains(c)) {
            return Err("Use um nome sem barras ou caracteres de controle.".into());
        }
        if self.items.iter().any(|item| {
            item.parent == self.folder && item.name.to_lowercase() == name.to_lowercase()
        }) {
            return Err("Já existe um item com esse nome nesta pasta.".into());
        }
        let id = self.items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
        self.items.push(Item {
            id,
            name: name.into(),
            provider: Provider::OneDrive,
            parent: self.folder,
            modified: "2026-12-09".into(),
            bytes: 0,
            directory: true,
            favorite: false,
        });
        if matches!(self.section, Section::Favorites | Section::Recent) {
            self.section = Section::All;
        }
        self.selected = Some(id);
        self.query.clear();
        self.filters = Filters::default();
        self.scenario = Scenario::Ready;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn explorer() -> Explorer {
        let mut explorer = Explorer::default();
        explorer.reset(true);
        explorer
    }

    #[test]
    fn sort_orders_keep_folders_first_and_sort_each_group() {
        let mut explorer = explorer();
        for sort in SortOrder::ALL {
            explorer.filters.sort = sort;
            let results = explorer.results();
            for pair in results.windows(2) {
                let [a, b] = pair else { unreachable!() };
                assert!(!b.directory || a.directory);
                if a.directory != b.directory {
                    continue;
                }
                match sort {
                    SortOrder::NameAscending => {
                        assert!(a.name.to_lowercase() <= b.name.to_lowercase())
                    }
                    SortOrder::NameDescending => {
                        assert!(a.name.to_lowercase() >= b.name.to_lowercase())
                    }
                    SortOrder::ModifiedNewest => assert!(a.modified >= b.modified),
                    SortOrder::ModifiedOldest => assert!(a.modified <= b.modified),
                }
            }
        }
    }

    #[test]
    fn scoped_search_combines_type_provider_and_folder() {
        let mut explorer = explorer();
        explorer.query = "orçamento".into();
        assert_eq!(explorer.results().len(), 1);
        explorer.filters.current_section_only = true;
        assert!(explorer.results().is_empty());
        explorer.folder = Some(1);
        explorer.filters.kind = ItemType::Files;
        explorer.filters.provider = Some(Provider::OneDrive);
        assert_eq!(explorer.results()[0].id, 6);
        explorer.filters.provider = Some(Provider::Dropbox);
        assert!(explorer.results().is_empty());
        explorer.filters = Filters::default();
        assert_eq!(explorer.results().len(), 1);
    }

    #[test]
    fn recent_defaults_to_newest_but_allows_explicit_name_sort() {
        let mut explorer = explorer();
        explorer.navigate(Section::Recent);
        assert_eq!(explorer.filters.sort, SortOrder::ModifiedNewest);
        explorer.filters.sort = SortOrder::NameAscending;
        let files: Vec<_> = explorer
            .results()
            .into_iter()
            .filter(|item| !item.directory)
            .collect();
        assert!(
            files
                .windows(2)
                .all(|pair| pair[0].name.to_lowercase() <= pair[1].name.to_lowercase())
        );
    }
}
