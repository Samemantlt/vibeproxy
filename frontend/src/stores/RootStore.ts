import React from 'react';
import { makeAutoObservable, runInAction } from 'mobx';
import { api, Subscription, Profile, Inbound, Template, SessionDetail, Settings, AppEvent, connectEventWebSocket } from '../api/client';

export interface LogLine {
  line: string;
  stream: 'stdout' | 'stderr';
  timestamp: string;
}

export class SubscriptionStore {
  rootStore: RootStore;
  subscriptions: Subscription[] = [];
  loading = false;
  refreshing: Record<string, boolean> = {};

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getSubscriptions();
      runInAction(() => {
        this.subscriptions = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async add(name: string, url: string) {
    try {
      const newSub = await api.createSubscription(name, url);
      runInAction(() => {
        this.subscriptions.unshift({ ...newSub, profile_count: 0 });
      });
      // Trigger a refresh automatically to populate profiles
      this.refresh(newSub.id);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to add subscription: ${(e as Error).message}`);
    }
  }

  async delete(id: string) {
    try {
      await api.deleteSubscription(id);
      runInAction(() => {
        this.subscriptions = this.subscriptions.filter(s => s.id !== id);
      });
      // Also reload profiles since they cascade delete
      this.rootStore.profileStore.fetchAll();
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to delete subscription: ${(e as Error).message}`);
    }
  }

  async refresh(id: string) {
    runInAction(() => {
      this.refreshing[id] = true;
    });
    try {
      const res = await api.refreshSubscription(id);
      this.rootStore.addNotification(
        'success',
        `Refreshed! Found ${res.total_uris} URIs (inserted ${res.inserted}, skipped ${res.skipped}).`
      );
      this.fetchAll();
      this.rootStore.profileStore.fetchAll();
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to refresh: ${(e as Error).message}`);
    } finally {
      runInAction(() => {
        this.refreshing[id] = false;
      });
    }
  }
}

export class ProfileStore {
  rootStore: RootStore;
  profiles: Profile[] = [];
  selectedProfileIds: string[] = []; // For session startup (ordered outbound chain)
  loading = false;

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getProfiles();
      runInAction(() => {
        this.profiles = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async deleteProfile(id: string) {
    try {
      await api.deleteProfile(id);
      runInAction(() => {
        this.profiles = this.profiles.filter(p => p.id !== id);
        this.selectedProfileIds = this.selectedProfileIds.filter(pid => pid !== id);
      });
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to delete profile: ${(e as Error).message}`);
    }
  }

  toggleProfileSelection(id: string) {
    const idx = this.selectedProfileIds.indexOf(id);
    if (idx === -1) {
      this.selectedProfileIds.push(id);
    } else {
      this.selectedProfileIds.splice(idx, 1);
    }
  }

  clearSelection() {
    this.selectedProfileIds = [];
  }

  moveSelectedProfile(index: number, direction: 'up' | 'down') {
    const newIdx = direction === 'up' ? index - 1 : index + 1;
    if (newIdx < 0 || newIdx >= this.selectedProfileIds.length) return;
    const temp = this.selectedProfileIds[index];
    this.selectedProfileIds[index] = this.selectedProfileIds[newIdx];
    this.selectedProfileIds[newIdx] = temp;
  }
}

export class InboundStore {
  rootStore: RootStore;
  inbounds: Inbound[] = [];
  selectedInboundIds: string[] = []; // For session startup
  loading = false;

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getInbounds();
      runInAction(() => {
        this.inbounds = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async create(label: string | null, protocol: string, bind: string, port: number) {
    try {
      const newInbound = await api.createInbound(label, protocol, bind, port);
      runInAction(() => {
        this.inbounds.push(newInbound);
      });
      this.rootStore.addNotification('success', `Created inbound on port ${port}`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to create inbound: ${(e as Error).message}`);
    }
  }

  async update(id: string, updates: Partial<Omit<Inbound, 'id' | 'created_at'>>) {
    try {
      const updated = await api.updateInbound(id, updates);
      runInAction(() => {
        const idx = this.inbounds.findIndex(i => i.id === id);
        if (idx !== -1) this.inbounds[idx] = updated;
      });
      this.rootStore.addNotification('success', `Updated inbound`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to update inbound: ${(e as Error).message}`);
    }
  }

  async delete(id: string) {
    try {
      await api.deleteInbound(id);
      runInAction(() => {
        this.inbounds = this.inbounds.filter(i => i.id !== id);
        this.selectedInboundIds = this.selectedInboundIds.filter(iid => iid !== id);
      });
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to delete inbound: ${(e as Error).message}`);
    }
  }

  toggleInboundSelection(id: string) {
    const idx = this.selectedInboundIds.indexOf(id);
    if (idx === -1) {
      this.selectedInboundIds.push(id);
    } else {
      this.selectedInboundIds.splice(idx, 1);
    }
  }

  clearSelection() {
    this.selectedInboundIds = [];
  }
}

export class TemplateStore {
  rootStore: RootStore;
  templates: Template[] = [];
  loading = false;

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getTemplates();
      runInAction(() => {
        this.templates = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async create(name: string, description: string | null, body: string) {
    try {
      const newTpl = await api.createTemplate(name, description, body);
      runInAction(() => {
        this.templates.push(newTpl);
      });
      this.rootStore.addNotification('success', `Created template "${name}"`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to create template: ${(e as Error).message}`);
    }
  }

  async update(id: string, name?: string, description?: string | null, body?: string) {
    try {
      const updated = await api.updateTemplate(id, name, description, body);
      runInAction(() => {
        const idx = this.templates.findIndex(t => t.id === id);
        if (idx !== -1) this.templates[idx] = updated;
      });
      this.rootStore.addNotification('success', `Updated template`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to update template: ${(e as Error).message}`);
    }
  }

  async delete(id: string) {
    try {
      await api.deleteTemplate(id);
      runInAction(() => {
        this.templates = this.templates.filter(t => t.id !== id);
      });
      this.rootStore.addNotification('success', `Deleted template`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to delete template: ${(e as Error).message}`);
    }
  }

  async preview(id: string, inboundIds: string[], outboundProfileIds: string[]) {
    try {
      return await api.previewTemplate(id, inboundIds, outboundProfileIds);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to preview config: ${(e as Error).message}`);
      throw e;
    }
  }
}

export class SessionStore {
  rootStore: RootStore;
  sessions: SessionDetail[] = [];
  loading = false;
  // Buffer of log lines per session ID
  logBuffers = new Map<string, LogLine[]>();

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getSessions();
      runInAction(() => {
        this.sessions = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async startSession(templateId: string, inboundIds: string[], outboundProfileIds: string[], name?: string) {
    try {
      const newSession = await api.createSession(templateId, inboundIds, outboundProfileIds, name);
      runInAction(() => {
        this.sessions.unshift(newSession);
      });
      this.rootStore.addNotification('success', `Session "${newSession.name || newSession.id.substring(0, 8)}" started`);
      return newSession;
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to start session: ${(e as Error).message}`);
      throw e;
    }
  }

  async stopSession(id: string) {
    try {
      await api.stopSession(id);
      runInAction(() => {
        const s = this.sessions.find(item => item.id === id);
        if (s) s.status = 'stopped';
      });
      this.rootStore.addNotification('success', `Session stopped`);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to stop session: ${(e as Error).message}`);
    }
  }

  async inspectConfig(id: string) {
    try {
      return await api.getSessionConfig(id);
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to fetch session config: ${(e as Error).message}`);
      throw e;
    }
  }

  addLogLine(sessionId: string, line: string, stream: 'stdout' | 'stderr') {
    let buf = this.logBuffers.get(sessionId);
    if (!buf) {
      buf = [];
      this.logBuffers.set(sessionId, buf);
    }
    const timestamp = new Date().toLocaleTimeString();
    buf.push({ line, stream, timestamp });
    if (buf.length > 500) {
      buf.shift();
    }
  }

  clearLogs(sessionId: string) {
    this.logBuffers.set(sessionId, []);
  }

  updateSessionStatus(sessionId: string, status: 'running' | 'stopped' | 'crashed') {
    const s = this.sessions.find(item => item.id === sessionId);
    if (s) {
      s.status = status;
    } else {
      // Re-fetch all sessions if we get an event for an unknown session (e.g. freshly started)
      this.fetchAll();
    }
  }
}

export class SettingsStore {
  rootStore: RootStore;
  settings: Settings = {};
  loading = false;

  constructor(rootStore: RootStore) {
    makeAutoObservable(this, { rootStore: false });
    this.rootStore = rootStore;
  }

  async fetchAll() {
    this.loading = true;
    try {
      const data = await api.getSettings();
      runInAction(() => {
        this.settings = data;
      });
    } catch (e) {
      console.error(e);
    } finally {
      runInAction(() => {
        this.loading = false;
      });
    }
  }

  async update(updates: Partial<Settings>) {
    try {
      const data = await api.updateSettings(updates);
      runInAction(() => {
        this.settings = data;
      });
      this.rootStore.addNotification('success', 'Settings saved successfully');
    } catch (e) {
      this.rootStore.addNotification('error', `Failed to save settings: ${(e as Error).message}`);
    }
  }
}

export interface Notification {
  id: string;
  type: 'success' | 'error' | 'info';
  message: string;
}

export class RootStore {
  subscriptionStore: SubscriptionStore;
  profileStore: ProfileStore;
  inboundStore: InboundStore;
  templateStore: TemplateStore;
  sessionStore: SessionStore;
  settingsStore: SettingsStore;

  notifications: Notification[] = [];
  wsConnected = false;
  private ws: WebSocket | null = null;

  constructor() {
    makeAutoObservable(this);
    this.subscriptionStore = new SubscriptionStore(this);
    this.profileStore = new ProfileStore(this);
    this.inboundStore = new InboundStore(this);
    this.templateStore = new TemplateStore(this);
    this.sessionStore = new SessionStore(this);
    this.settingsStore = new SettingsStore(this);

    this.initWebSocket();
  }

  initWebSocket() {
    if (this.ws) {
      this.ws.close();
    }

    try {
      this.ws = connectEventWebSocket((event: AppEvent) => {
        this.handleWebSocketEvent(event);
      });

      this.ws.onopen = () => {
        runInAction(() => {
          this.wsConnected = true;
        });
      };

      this.ws.onclose = () => {
        runInAction(() => {
          this.wsConnected = false;
        });
        // Auto reconnect after 3 seconds
        setTimeout(() => {
          this.initWebSocket();
        }, 3000);
      };

      this.ws.onerror = () => {
        runInAction(() => {
          this.wsConnected = false;
        });
      };
    } catch (e) {
      console.error('WebSocket connection failed:', e);
      setTimeout(() => {
        this.initWebSocket();
      }, 5000);
    }
  }

  private handleWebSocketEvent(event: AppEvent) {
    const { type, data } = event;
    switch (type) {
      case 'SessionStarted':
        this.sessionStore.updateSessionStatus(data.session_id, 'running');
        break;
      case 'SessionStopped':
        this.sessionStore.updateSessionStatus(data.session_id, 'stopped');
        break;
      case 'SessionCrashed':
        this.sessionStore.updateSessionStatus(data.session_id, 'crashed');
        this.addNotification('error', `Session ${data.session_id.substring(0, 8)} crashed (exit code: ${data.exit_code ?? 'unknown'})`);
        break;
      case 'LogLine':
        this.sessionStore.addLogLine(data.session_id, data.line, data.stream);
        break;
      case 'SubscriptionRefreshed':
        // Trigger a background reload
        this.subscriptionStore.fetchAll();
        this.profileStore.fetchAll();
        break;
    }
  }

  addNotification(type: 'success' | 'error' | 'info', message: string) {
    const id = Math.random().toString(36).substring(2, 9);
    runInAction(() => {
      this.notifications.push({ id, type, message });
    });
    setTimeout(() => {
      runInAction(() => {
        this.notifications = this.notifications.filter(n => n.id !== id);
      });
    }, 4000);
  }

  removeNotification(id: string) {
    this.notifications = this.notifications.filter(n => n.id !== id);
  }
}

export const rootStore = new RootStore();
export const RootStoreContext = React.createContext(rootStore); // Wait, React is not defined, we should import or use context standard
