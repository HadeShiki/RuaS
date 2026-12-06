// Notifications Store - Toast/notification management
import { writable, derived } from 'svelte/store';
import { browser } from '$app/environment';
import type { Toast } from '$lib/types';

function createNotificationsStore() {
  const { subscribe, update } = writable<Toast[]>([]);

  let nextId = 0;

  function generateId(): string {
    return `toast-${Date.now()}-${nextId++}`;
  }

  return {
    subscribe,

    add: (toast: Omit<Toast, 'id'>): string => {
      const id = generateId();
      const newToast: Toast = { ...toast, id };
      
      update(toasts => [...toasts, newToast]);

      // Auto-dismiss
      if (toast.duration !== 0) {
        const duration = toast.duration ?? 5000;
        setTimeout(() => {
          update(toasts => toasts.filter(t => t.id !== id));
        }, duration);
      }

      return id;
    },

    remove: (id: string) => {
      update(toasts => toasts.filter(t => t.id !== id));
    },

    clear: () => {
      update(() => []);
    },

    // Convenience methods
    info: (title: string, message?: string, duration?: number) => 
      update(s => [...s, { id: generateId(), type: 'info', title, message, duration }]),
    
    success: (title: string, message?: string, duration?: number) => 
      update(s => [...s, { id: generateId(), type: 'success', title, message, duration }]),
    
    warning: (title: string, message?: string, duration?: number) => 
      update(s => [...s, { id: generateId(), type: 'warning', title, message, duration }]),
    
    error: (title: string, message?: string, duration?: number) => 
      update(s => [...s, { id: generateId(), type: 'error', title, message, duration: duration ?? 8000 }]),
    
    // With action
    action: (toast: Omit<Toast, 'id'> & { action: NonNullable<Toast['action']> }) => {
      const id = generateId();
      update(toasts => [...toasts, { ...toast, id }]);
      return id;
    },
  };
}

export const notifications = createNotificationsStore();

// Derived
export const notificationCount = derived(notifications, $n => $n.length);
export const hasNotifications = derived(notifications, $n => $n.length > 0);

// Tauri system notifications (native)
export async function showNativeNotification(title: string, body: string, icon?: string): Promise<void> {
  if (!browser) return;
  
  if (!('Notification' in window)) return;
  
  const permission = await Notification.requestPermission();
  if (permission !== 'granted') return;

  new Notification(title, { body, icon });
}