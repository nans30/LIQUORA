import { useEffect } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Sidebar } from "@/components/layout/Sidebar";
import { TitleBar } from "@/components/layout/TitleBar";
import { ToastViewport } from "@/components/ui/AchievementToast";
import { ErrorState, LoadingState } from "@/components/ui/StateView";
import { DesignSystemView } from "@/features/design-system/DesignSystemView";
import { HomeView } from "@/features/home/HomeView";
import { ProfileView } from "@/features/profile/ProfileView";
import { SettingsView } from "@/features/settings/SettingsView";
import { getDictionary } from "@/lib/i18n";
import { toggleFullscreenWindow } from "@/lib/ipc";
import { useAppStore } from "@/stores/appStore";

export function App() {
  const bootstrap = useAppStore((s) => s.bootstrap);
  const loading = useAppStore((s) => s.loading);
  const error = useAppStore((s) => s.error);
  const activeSection = useAppStore((s) => s.activeSection);
  const savingProfile = useAppStore((s) => s.savingProfile);
  const refreshingHealth = useAppStore((s) => s.refreshingHealth);

  const initialize = useAppStore((s) => s.initialize);
  const refreshHealth = useAppStore((s) => s.refreshHealth);
  const setActiveSection = useAppStore((s) => s.setActiveSection);
  const setSetting = useAppStore((s) => s.setSetting);
  const saveProfile = useAppStore((s) => s.saveProfile);

  useEffect(() => {
    void initialize();
  }, [initialize]);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "b") {
        event.preventDefault();
        if (bootstrap) {
          void setSetting("sidebarCollapsed", !bootstrap.settings.sidebarCollapsed);
        }
      }
      if (event.key === "F11") {
        event.preventDefault();
        void toggleFullscreenWindow();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [bootstrap, setSetting]);

  const language = bootstrap?.settings.language ?? "en";
  const dict = getDictionary(language);
  const reducedMotion = bootstrap?.settings.reducedMotion ?? false;

  return (
    <div className="h-screen w-screen flex flex-col bg-[#0A0A0C] text-[#F5F5F5] liquora-grain overflow-hidden">
      <TitleBar
        dict={dict}
        journalMode={bootstrap?.health.journalMode ?? ""}
        schemaVersion={bootstrap?.health.schemaVersion ?? 1}
      />

      <div className="flex flex-1 min-h-0 overflow-hidden">
        {bootstrap ? (
          <Sidebar
            dict={dict}
            activeSection={activeSection}
            collapsed={bootstrap.settings.sidebarCollapsed}
            profile={bootstrap.profile}
            onSelectSection={setActiveSection}
            onToggleCollapse={() =>
              void setSetting("sidebarCollapsed", !bootstrap.settings.sidebarCollapsed)
            }
          />
        ) : null}

        <main className="flex-1 min-w-0 overflow-y-auto px-6 py-7 lg:px-10 lg:py-8">
          <div className="max-w-6xl mx-auto">
            {loading ? (
              <LoadingState label="Initializing LIQUORA core and SQLite engine..." />
            ) : error || !bootstrap ? (
              <ErrorState
                title="Unable to initialize LIQUORA core"
                message={error ?? "Bootstrap payload unavailable"}
                onRetry={() => void initialize()}
                retryLabel="Retry Initialization"
              />
            ) : (
              <AnimatePresence mode="wait" initial={false}>
                <motion.div
                  key={activeSection}
                  initial={reducedMotion ? { opacity: 1 } : { opacity: 0, y: 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={reducedMotion ? { opacity: 1 } : { opacity: 0, y: -4 }}
                  transition={{ duration: 0.16, ease: "easeOut" }}
                >
                  {activeSection === "home" ? (
                    <HomeView
                      dict={dict}
                      health={bootstrap.health}
                      summary={bootstrap.summary}
                      refreshing={refreshingHealth}
                      onRefreshHealth={() => void refreshHealth()}
                      onNavigate={setActiveSection}
                    />
                  ) : activeSection === "profile" ? (
                    <ProfileView
                      dict={dict}
                      profile={bootstrap.profile}
                      saving={savingProfile}
                      onSave={saveProfile}
                    />
                  ) : activeSection === "design-system" ? (
                    <DesignSystemView
                      dict={dict}
                      achievementSound={bootstrap.settings.achievementSound}
                    />
                  ) : (
                    <SettingsView
                      dict={dict}
                      settings={bootstrap.settings}
                      health={bootstrap.health}
                      onUpdateSetting={setSetting}
                    />
                  )}
                </motion.div>
              </AnimatePresence>
            )}
          </div>
        </main>
      </div>

      <ToastViewport
        position={bootstrap?.settings.notificationPosition ?? "bottom-right"}
        reducedMotion={reducedMotion}
      />
    </div>
  );
}

export default App;
