import type { LanguageCode } from "@/types/ipc";

export interface Dictionary {
  tagline: string;
  nav: {
    coreGroup: string;
    home: string;
    profile: string;
    designSystem: string;
    settings: string;
    collapseSidebar: string;
    expandSidebar: string;
  };
  titlebar: {
    dbConnected: string;
    previewMode: string;
    fullscreen: string;
    minimize: string;
    maximize: string;
    close: string;
  };
  home: {
    heading: string;
    subtitle: string;
    refreshStatus: string;
    emptyLibraryTitle: string;
    emptyLibraryBody: string;
    openSettings: string;
    openDesignSystem: string;
    dbMetricsTitle: string;
    librarySnapshotTitle: string;
    roadmapTitle: string;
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
    backgroundTrackingLabel: string;
    backgroundTrackingDesc: string;
    autoStartLabel: string;
    autoStartDesc: string;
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
    coreGroup: "Workspace",
    home: "Home",
    profile: "INK Passport",
    designSystem: "Design System",
    settings: "Settings",
    collapseSidebar: "Collapse sidebar",
    expandSidebar: "Expand sidebar",
  },
  titlebar: {
    dbConnected: "SQLite WAL",
    previewMode: "Preview",
    fullscreen: "Toggle fullscreen",
    minimize: "Minimize window",
    maximize: "Maximize or restore window",
    close: "Close window",
  },
  home: {
    heading: "Phase 1 Foundation Active",
    subtitle:
      "Core Rust engine, versioned SQLite database, and LIQUORA design system are running locally with zero external dependencies.",
    refreshStatus: "Refresh Diagnostics",
    emptyLibraryTitle: "Your game library is empty",
    emptyLibraryBody:
      "LIQUORA never displays fake titles or invented hours. Automated local game detection, manual .exe import, and platform scanners arrive next in Phases 2 to 5.",
    openSettings: "Configure Preferences",
    openDesignSystem: "Inspect Design System",
    dbMetricsTitle: "Engine & SQLite Diagnostics",
    librarySnapshotTitle: "Live Database Totals",
    roadmapTitle: "INK Ecosystem Delivery Track",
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
    backgroundTrackingLabel: "Background Playtime Tracking",
    backgroundTrackingDesc: "Prepare background process monitoring for games launched outside LIQUORA (Phase 4).",
    autoStartLabel: "Start with Windows",
    autoStartDesc: "Store preference for automatic launch at Windows sign-in (wired to OS startup in Phase 10).",
    portableModeLabel: "Portable Data Mode",
    portableModeDesc: "Keep configuration flag ready for self-contained portable installs.",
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
    coreGroup: "Ruang Kerja",
    home: "Beranda",
    profile: "INK Passport",
    designSystem: "Sistem Desain",
    settings: "Pengaturan",
    collapseSidebar: "Perkecil sidebar",
    expandSidebar: "Perluas sidebar",
  },
  titlebar: {
    dbConnected: "SQLite WAL",
    previewMode: "Pratinjau",
    fullscreen: "Mode layar penuh",
    minimize: "Perkecil jendela",
    maximize: "Perbesar atau pulihkan jendela",
    close: "Tutup aplikasi",
  },
  home: {
    heading: "Fondasi Phase 1 Aktif",
    subtitle:
      "Mesin inti Rust, database SQLite termigrasi, dan sistem desain LIQUORA berjalan penuh secara lokal tanpa ketergantungan eksternal.",
    refreshStatus: "Muat Ulang Diagnostik",
    emptyLibraryTitle: "Koleksi game masih kosong",
    emptyLibraryBody:
      "LIQUORA tidak pernah menampilkan judul game palsu atau statistik buatan. Deteksi game lokal, impor .exe manual, dan pemindai platform hadir di Phase 2 sampai 5.",
    openSettings: "Atur Preferensi",
    openDesignSystem: "Buka Sistem Desain",
    dbMetricsTitle: "Diagnostik Mesin & SQLite",
    librarySnapshotTitle: "Total Database Langsung",
    roadmapTitle: "Jalur Pengembangan Ekosistem INK",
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
    backgroundTrackingLabel: "Pelacakan Playtime Latar Belakang",
    backgroundTrackingDesc: "Simpan preferensi pemantauan proses game yang dibuka di luar LIQUORA (Phase 4).",
    autoStartLabel: "Jalankan Saat Windows Menyala",
    autoStartDesc: "Simpan preferensi startup otomatis Windows (terhubung ke OS di Phase 10).",
    portableModeLabel: "Mode Data Portabel",
    portableModeDesc: "Siapkan preferensi penyimpanan lokal untuk mode portabel.",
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
