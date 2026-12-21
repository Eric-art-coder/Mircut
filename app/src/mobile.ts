export type MobilePlatform = "android" | "ios" | null;

export interface MobileEnvironment {
  platform: MobilePlatform;
  isMobile: boolean;
  isTouch: boolean;
  safeAreaTop: number;
  safeAreaBottom: number;
}

export interface TauriMobileInfo {
  platform: "android" | "ios" | "desktop";
  isMobile: boolean;
  ffmpegSupported: boolean;
  nativeMediaSupported: boolean;
  projectExportSupported: boolean;
  aiModelsSupported: boolean;
}

export interface TauriMobilePaths {
  appData: string;
  cache: string;
  temp: string;
}

export async function getTauriMobileInfo(): Promise<TauriMobileInfo | null> {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<TauriMobileInfo>("get_mobile_info");
  } catch {
    return null;
  }
}

export async function getTauriMobilePaths(): Promise<TauriMobilePaths | null> {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<TauriMobilePaths>("get_mobile_paths");
  } catch {
    return null;
  }
}

function readCssInset(name: string): number {
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  const parsed = Number.parseFloat(value);
  return Number.isFinite(parsed) ? parsed : 0;
}

export function getMobileEnvironment(): MobileEnvironment {
  const ua = navigator.userAgent || "";
  const platform: MobilePlatform =
    /Android/i.test(ua) ? "android" :
    /iPhone|iPad|iPod/i.test(ua) ? "ios" :
    null;

  return {
    platform,
    isMobile: platform !== null,
    isTouch: navigator.maxTouchPoints > 0,
    safeAreaTop: readCssInset("--sat"),
    safeAreaBottom: readCssInset("--sab"),
  };
}
