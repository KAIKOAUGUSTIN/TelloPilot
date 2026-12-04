// Rótulos e ícones das condições de voo (ver crates/tello-core/src/conditions.rs).

import type { IconName } from './icons';
import type { Condition } from './types';

export const CONDITIONS: Record<Condition, { label: string; icon: IconName }> = {
  low_light: { label: 'Low light', icon: 'sun-dim' },
  wind: { label: 'Strong wind', icon: 'wind' },
  weak_signal: { label: 'Weak Wi-Fi', icon: 'wifi-low' },
  high_altitude: { label: 'Above 6 m', icon: 'mountain' },
};
