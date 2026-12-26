import type { Group } from "three";
/** Achsen: x ab Heck nach vorn, y ab Wasserlinie nach oben, z nach Steuerbord, Meter */
export function baueObrigado(): { wurzel: Group; gruppen: Record<string, Group> };
