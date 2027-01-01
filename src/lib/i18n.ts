import type { LanguageCode } from "@/types/ipc";

export interface Dictionary {
  tagline: string;
  nav: {
    coreGroup: string;
    collectionsGroup: string;
    utilitiesGroup: string;
    home: string;
    library: string;
    achievements: string;
    playtime: string;
    vault: string;
    workshop: string;
    downloads: string;
    profile: string;
    designSystem: string;
    settings: string;
    newCollection: string;
    noCollections: string;
    collapseSidebar: string;
    expandSidebar: string;
  };
  titlebar: {
    dbConnected: string;
    previewMode: string;
    bigPicture: string;
    fullscreen: string;
    minimize: string;
    maximize: string;
    close: string;
  };
  home: {
    heading: string;
    subtitle: string;
    addGame: string;
    openLibrary: string;
    refreshStatus: string;
    featuredLabel: string;
    quickLaunch: string;
    viewDetails: string;
    continuePlaying: string;
    recentlyPlayed: string;
    favoriteGames: string;
    recentlyAdded: string;
    weeklyPlaytime: string;
    recentAchievements: string;
    emptyLibraryTitle: string;
    emptyLibraryBody: string;
    noRecentAchievements: string;
    noWeeklySessions: string;
  };
  library: {
    heading: string;
    addGame: string;
    searchPlaceholder: string;
    allGames: string;
    favorites: string;
    hidden: string;
    allPlatforms: string;
    allGenres: string;
    allYears: string;
    allStatuses: string;
    sortTitle: string;
    sortLastPlayed: string;
    sortPlaytime: string;
    sortAdded: string;
    sortYear: string;
    resetFilters: string;
    emptyTitle: string;
    emptyBody: string;
    filteredEmptyTitle: string;
    filteredEmptyBody: string;
    gridView: string;
    listView: string;
    manageCollections: string;
  };
  details: {
    backToLibrary: string;
    play: string;
    editDetails: string;
    collections: string;
    favorite: string;
    unfavorite: string;
    hide: string;
    unhide: string;
    deleteGame: string;
    description: string;
    noDescription: string;
    metadata: string;
    developer: string;
    publisher: string;
    releaseDate: string;
    genres: string;
    version: string;
    size: string;
    playtime: string;
    localPlaytime: string;
    platformPlaytime: string;
    lastPlayed: string;
    achievements: string;
    noAchievements: string;
    installLocation: string;
    saveLocation: string;
    launchArgs: string;
    openFolder: string;
    personalNotes: string;
    saveNotes: string;
    notesPlaceholder: string;
    mediaGallery: string;
    systemRequirements: string;
    minimumReq: string;
    recommendedReq: string;
    noRequirements: string;
  };
  profile: {
    heading: string;
    subtitle: string;
    usernameLabel: string;
    bioLabel: string;
    saveButton: string;
    saving: string;
    savedToast: string;
    offlineBadge: string;
  };
  settings: {
    heading: string;
    subtitle: string;
    languageLabel: string;
    languageDesc: string;
    reducedMotionLabel: string;
    reducedMotionDesc: string;
    notificationPosLabel: string;
    notificationPosDesc: string;
    achievementSoundLabel: string;
    achievementSoundDesc: string;
    inkMemoryLabel: string;
    inkMemoryDesc: string;
    autoBackupSavesLabel: string;
    autoBackupSavesDesc: string;
    backgroundTrackingLabel: string;
    backgroundTrackingDesc: string;
    autoStartLabel: string;
    autoStartDesc: string;
    minimizeToTrayLabel: string;
    minimizeToTrayDesc: string;
    discordRpcLabel: string;
    discordRpcDesc: string;
    portableModeLabel: string;
    portableModeDesc: string;
    testToastButton: string;
    storageTitle: string;
    aboutTitle: string;
  };
  designSystem: {
    heading: string;
    subtitle: string;
    testTrophyButton: string;
    openModalButton: string;
    contextMenuHint: string;
  };
}

const EN: Dictionary = {
  tagline: "All Your Games. One Flow.",
  nav: {
    coreGroup: "Hub",
    collectionsGroup: "Collections",
    utilitiesGroup: "System",
    home: "Home",
    library: "Library",
    achievements: "INK Trophy",
    playtime: "INK Pulse",
    vault: "INK Vault",
    workshop: "INK Workshop",
    downloads: "Downloads",
    profile: "INK Passport",
    designSystem: "Design System",
    settings: "Settings",
    newCollection: "New Collection",
    noCollections: "No collections yet",
    collapseSidebar: "Collapse sidebar",
    expandSidebar: "Expand sidebar",
  },
  titlebar: {
    dbConnected: "SQLite WAL",
    previewMode: "Preview",
    bigPicture: "Big Picture Mode (Ctrl+Shift+B)",
    fullscreen: "Toggle fullscreen",
    minimize: "Minimize window",
    maximize: "Maximize or restore window",
    close: "Close window",
  },
  home: {
    heading: "Your Flow Starts Here",
    subtitle:
      "Add local executables or organize cross-platform titles into LIQUORA. Every metric reflects your real local SQLite database.",
    addGame: "Add Game",
    openLibrary: "Open Library",
    refreshStatus: "Refresh",
    featuredLabel: "Featured Title",
    quickLaunch: "Play",
    viewDetails: "Game Details",
    continuePlaying: "Continue Playing",
    recentlyPlayed: "Recently Played",
    favoriteGames: "Favorite Games",
    recentlyAdded: "Recently Added",
    weeklyPlaytime: "Weekly Playtime (Last 7 Days)",
    recentAchievements: "Recent INK Trophies",
    emptyLibraryTitle: "No games in your library yet",
    emptyLibraryBody:
      "LIQUORA never fabricates titles or playtime. Add a game manually now, or wait for automated folder and platform scanners in Phases 3 and 5.",
    noRecentAchievements: "No INK Trophies unlocked yet. Achievement tracking arrives in Phase 7.",
    noWeeklySessions: "No play sessions recorded in the last 7 days.",
  },
  library: {
    heading: "Library",
    addGame: "Add Game",
    searchPlaceholder: "Search title, developer, or genre...",
    allGames: "All",
    favorites: "Favorites",
    hidden: "Hidden",
    allPlatforms: "All Platforms",
    allGenres: "All Genres",
    allYears: "All Years",
    allStatuses: "All Statuses",
    sortTitle: "Title",
    sortLastPlayed: "Last Played",
    sortPlaytime: "Playtime",
    sortAdded: "Recently Added",
    sortYear: "Release Year",
    resetFilters: "Reset Filters",
    emptyTitle: "Your library is empty",
    emptyBody:
      "Add your first game with its executable, platform, genres, and custom portrait cover to build your unified collection.",
    filteredEmptyTitle: "No games match these filters",
    filteredEmptyBody: "Adjust your search query, platform, genre, year, or collection filter.",
    gridView: "Portrait grid view",
    listView: "Compact list view",
    manageCollections: "Collections",
  },
  details: {
    backToLibrary: "Back to Library",
    play: "Play",
    editDetails: "Edit Details",
    collections: "Collections",
    favorite: "Favorite",
    unfavorite: "Favorited",
    hide: "Hide",
    unhide: "Unhide",
    deleteGame: "Delete",
    description: "About This Game",
    noDescription: "No description added yet. Use Edit Details to write or paste a game summary.",
    metadata: "Details & Paths",
    developer: "Developer",
    publisher: "Publisher",
    releaseDate: "Release Date",
    genres: "Genres",
    version: "Game Version",
    size: "Install Size",
    playtime: "Total Playtime",
    localPlaytime: "Local Tracked",
    platformPlaytime: "Platform Imported",
    lastPlayed: "Last Played",
    achievements: "INK Trophy Progress",
    noAchievements: "No achievements synced for this title yet.",
    installLocation: "Installation Directory",
    saveLocation: "Save Game Location",
    launchArgs: "Launch Arguments",
    openFolder: "Open Folder",
    personalNotes: "Personal Notes",
    saveNotes: "Save Notes",
    notesPlaceholder: "Mod load order, build notes, controller mappings, or boss reminders...",
    mediaGallery: "Artwork, Screenshots & Trailer",
    systemRequirements: "System Requirements",
    minimumReq: "Minimum",
    recommendedReq: "Recommended",
    noRequirements: "No system requirements recorded yet. Add them in Edit Details.",
  },
  profile: {
    heading: "INK Passport",
    subtitle: "Offline-first local player profile stored directly in SQLite without mandatory login.",
    usernameLabel: "Display Name",
    bioLabel: "Bio",
    saveButton: "Save Profile",
    saving: "Saving...",
    savedToast: "Profile saved to SQLite",
    offlineBadge: "Offline Profile",
  },
  settings: {
    heading: "Settings",
    subtitle: "Every preference below writes directly to the local SQLite app_settings table.",
    languageLabel: "Interface Language",
    languageDesc: "Switch UI language between English and Bahasa Indonesia immediately.",
    reducedMotionLabel: "Reduced Motion",
    reducedMotionDesc: "Disable non-essential interface transitions and microinteractions.",
    notificationPosLabel: "INK Trophy Notification Position",
    notificationPosDesc: "Choose which corner displays real-time trophy and system notifications.",
    achievementSoundLabel: "Achievement Unlock Sound",
    achievementSoundDesc: "Play a crisp synthesized chime when an INK Trophy unlocks.",
    inkMemoryLabel: "INK Memory Auto-Capture",
    inkMemoryDesc: "Automatically save a PNG screenshot when a local INK Trophy unlocks.",
    autoBackupSavesLabel: "INK Vault Auto-Backup",
    autoBackupSavesDesc: "Automatically compress a save game backup when a tracked session ends.",
    backgroundTrackingLabel: "Background Playtime Tracking",
    backgroundTrackingDesc: "Store background tracking preference for games launched outside LIQUORA (Phase 4).",
    autoStartLabel: "Start with Windows",
    autoStartDesc: "Automatically launch LIQUORA on Windows sign-in via HKCU Run registry.",
    minimizeToTrayLabel: "Minimize to System Tray",
    minimizeToTrayDesc: "Closing the window hides LIQUORA to the system tray while background tracking stays active.",
    discordRpcLabel: "Discord Rich Presence",
    discordRpcDesc: "Broadcast your currently tracked LIQUORA game to local Discord over native IPC (opt-in).",
    portableModeLabel: "Portable Data Mode",
    portableModeDesc: "Write a portable.flag marker beside the executable for self-contained portable data storage.",
    testToastButton: "Preview INK Trophy Toast",
    storageTitle: "Database & Local Storage",
    aboutTitle: "About LIQUORA",
  },
  designSystem: {
    heading: "LIQUORA Design System",
    subtitle: "Interactive verification of palette tokens, typography, INK Trophy rarities, portrait covers, modals, context menu, and UI states.",
    testTrophyButton: "Trigger Trophy Toast",
    openModalButton: "Test Accessible Modal",
    contextMenuHint: "Right-click the portrait cover card below to test the custom LIQUORA context menu.",
  },
};

const ID: Dictionary = {
  tagline: "All Your Games. One Flow.",
  nav: {
    coreGroup: "Utama",
    collectionsGroup: "Koleksi",
    utilitiesGroup: "Sistem",
    home: "Beranda",
    library: "Perpustakaan",
    achievements: "INK Trophy",
    playtime: "INK Pulse",
    vault: "INK Vault",
    workshop: "INK Workshop",
    downloads: "Unduhan",
    profile: "INK Passport",
    designSystem: "Sistem Desain",
    settings: "Pengaturan",
    newCollection: "Koleksi Baru",
    noCollections: "Belum ada koleksi",
    collapseSidebar: "Perkecil sidebar",
    expandSidebar: "Perluas sidebar",
  },
  titlebar: {
    dbConnected: "SQLite WAL",
    previewMode: "Pratinjau",
    bigPicture: "Mode Big Picture (Ctrl+Shift+B)",
    fullscreen: "Mode layar penuh",
    minimize: "Perkecil jendela",
    maximize: "Perbesar atau pulihkan jendela",
    close: "Tutup aplikasi",
  },
  home: {
    heading: "Mulai Alur Bermainmu",
    subtitle:
      "Tambahkan file .exe lokal atau rapikan koleksi lintas platform di LIQUORA. Semua angka berasal langsung dari SQLite lokal.",
    addGame: "Tambah Game",
    openLibrary: "Buka Library",
    refreshStatus: "Muat Ulang",
    featuredLabel: "Game Unggulan",
    quickLaunch: "Mainkan",
    viewDetails: "Detail Game",
    continuePlaying: "Lanjut Bermain",
    recentlyPlayed: "Baru Dimainkan",
    favoriteGames: "Game Favorit",
    recentlyAdded: "Baru Ditambahkan",
    weeklyPlaytime: "Playtime Mingguan (7 Hari Terakhir)",
    recentAchievements: "INK Trophy Terbaru",
    emptyLibraryTitle: "Belum ada game di perpustakaan",
    emptyLibraryBody:
      "LIQUORA tidak pernah menampilkan judul atau jam bermain palsu. Tambahkan game secara manual sekarang, atau gunakan pemindai otomatis di Phase 3 dan 5.",
    noRecentAchievements: "Belum ada INK Trophy yang terbuka. Pelacakan achievement hadir di Phase 7.",
    noWeeklySessions: "Belum ada sesi bermain tercatat dalam 7 hari terakhir.",
  },
  library: {
    heading: "Perpustakaan Game",
    addGame: "Tambah Game",
    searchPlaceholder: "Cari judul, developer, atau genre...",
    allGames: "Semua",
    favorites: "Favorit",
    hidden: "Tersembunyi",
    allPlatforms: "Semua Platform",
    allGenres: "Semua Genre",
    allYears: "Semua Tahun",
    allStatuses: "Semua Status",
    sortTitle: "Judul",
    sortLastPlayed: "Terakhir Dimainkan",
    sortPlaytime: "Playtime",
    sortAdded: "Baru Ditambahkan",
    sortYear: "Tahun Rilis",
    resetFilters: "Reset Filter",
    emptyTitle: "Perpustakaan masih kosong",
    emptyBody:
      "Tambahkan game pertamamu lengkap dengan file .exe, platform, genre, dan sampul portrait kustom.",
    filteredEmptyTitle: "Tidak ada game yang cocok",
    filteredEmptyBody: "Ubah kata kunci pencarian atau filter platform, genre, tahun, dan koleksi.",
    gridView: "Tampilan grid portrait",
    listView: "Tampilan daftar ringkas",
    manageCollections: "Koleksi",
  },
  details: {
    backToLibrary: "Kembali ke Library",
    play: "Mainkan",
    editDetails: "Edit Detail",
    collections: "Koleksi",
    favorite: "Favorit",
    unfavorite: "Difavoritkan",
    hide: "Sembunyikan",
    unhide: "Tampilkan",
    deleteGame: "Hapus",
    description: "Tentang Game Ini",
    noDescription: "Belum ada deskripsi. Gunakan Edit Detail untuk menambahkan ringkasan game.",
    metadata: "Detail & Lokasi",
    developer: "Developer",
    publisher: "Publisher",
    releaseDate: "Tanggal Rilis",
    genres: "Genre",
    version: "Versi Game",
    size: "Ukuran Instalasi",
    playtime: "Total Playtime",
    localPlaytime: "Lokal LIQUORA",
    platformPlaytime: "Impor Platform",
    lastPlayed: "Terakhir Dimainkan",
    achievements: "Progres INK Trophy",
    noAchievements: "Belum ada achievement tersinkron untuk game ini.",
    installLocation: "Direktori Instalasi",
    saveLocation: "Lokasi Save Game",
    launchArgs: "Argumen Peluncuran",
    openFolder: "Buka Folder",
    personalNotes: "Catatan Pribadi",
    saveNotes: "Simpan Catatan",
    notesPlaceholder: "Daftar mod, catatan build, mapping controller, atau pengingat progres...",
    mediaGallery: "Artwork, Screenshot & Trailer",
    systemRequirements: "Spesifikasi Sistem",
    minimumReq: "Minimum",
    recommendedReq: "Rekomendasi",
    noRequirements: "Belum ada data spesifikasi sistem. Tambahkan melalui Edit Detail.",
  },
  profile: {
    heading: "INK Passport",
    subtitle: "Profil pemain lokal offline-first yang tersimpan langsung di SQLite tanpa kewajiban login.",
    usernameLabel: "Nama Tampilan",
    bioLabel: "Bio",
    saveButton: "Simpan Profil",
    saving: "Menyimpan...",
    savedToast: "Profil tersimpan ke SQLite",
    offlineBadge: "Profil Offline",
  },
  settings: {
    heading: "Pengaturan",
    subtitle: "Setiap preferensi di bawah ditulis langsung ke tabel app_settings di SQLite lokal.",
    languageLabel: "Bahasa Antarmuka",
    languageDesc: "Ganti bahasa aplikasi antara Bahasa Indonesia dan Inggris secara langsung.",
    reducedMotionLabel: "Kurangi Animasi",
    reducedMotionDesc: "Nonaktifkan transisi antarmuka dan mikrointeraksi non-esensial.",
    notificationPosLabel: "Posisi Notifikasi INK Trophy",
    notificationPosDesc: "Pilih sudut layar tempat notifikasi trophy dan sistem muncul.",
    achievementSoundLabel: "Suara Pembukaan Trophy",
    achievementSoundDesc: "Putar suara sintesis ringkas saat INK Trophy terbuka.",
    inkMemoryLabel: "Tangkap Otomatis INK Memory",
    inkMemoryDesc: "Simpan screenshot PNG otomatis setiap kali INK Trophy lokal terbuka.",
    autoBackupSavesLabel: "Backup Save Otomatis INK Vault",
    autoBackupSavesDesc: "Kompres cadangan save game otomatis setiap kali sesi bermain berakhir.",
    backgroundTrackingLabel: "Pelacakan Playtime Latar Belakang",
    backgroundTrackingDesc: "Simpan preferensi pemantauan proses game yang dibuka di luar LIQUORA (Phase 4).",
    autoStartLabel: "Jalankan Saat Windows Menyala",
    autoStartDesc: "Jalankan LIQUORA otomatis saat masuk Windows melalui registry startup HKCU.",
    minimizeToTrayLabel: "Sembunyikan ke System Tray",
    minimizeToTrayDesc: "Menutup jendela akan menyembunyikan LIQUORA ke system tray agar pelacakan tetap aktif.",
    discordRpcLabel: "Discord Rich Presence",
    discordRpcDesc: "Tampilkan game yang sedang dilacak LIQUORA di profil Discord lokal melalui IPC (opsional).",
    portableModeLabel: "Mode Data Portabel",
    portableModeDesc: "Buat penanda portable.flag di samping aplikasi untuk penyimpanan data mandiri.",
    testToastButton: "Uji Notifikasi INK Trophy",
    storageTitle: "Database & Penyimpanan Lokal",
    aboutTitle: "Tentang LIQUORA",
  },
  designSystem: {
    heading: "Sistem Desain LIQUORA",
    subtitle: "Verifikasi interaktif palet warna, tipografi, tingkat kelangkaan INK Trophy, sampul portrait, modal, menu klik kanan, dan state UI.",
    testTrophyButton: "Uji Notifikasi Trophy",
    openModalButton: "Uji Modal Aksesibel",
    contextMenuHint: "Klik kanan pada kartu sampul portrait di bawah untuk menguji custom context menu LIQUORA.",
  },
};

export function getDictionary(language: LanguageCode): Dictionary {
  return language === "id" ? ID : EN;
}
