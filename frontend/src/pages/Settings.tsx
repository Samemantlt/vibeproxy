import React, { useContext, useEffect, useState } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';

export const Settings: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const { settingsStore } = store;

  // Local state for editing fields
  const [binaryPath, setBinaryPath] = useState('');
  const [appPort, setAppPort] = useState('7878');
  const [openBrowser, setOpenBrowser] = useState('true');
  const [hwidEnabled, setHwidEnabled] = useState(true);
  const [customSystemParams, setCustomSystemParams] = useState('');
  const [hwidValue, setHwidValue] = useState('');
  const [deviceOs, setDeviceOs] = useState('');
  const [deviceModel, setDeviceModel] = useState('');
  const [deviceOsVersion, setDeviceOsVersion] = useState('');

  useEffect(() => {
    settingsStore.fetchAll();
  }, [settingsStore]);

  // Sync from store once fetched
  useEffect(() => {
    if (settingsStore.settings) {
      if (settingsStore.settings.xray_binary_path !== undefined) {
        setBinaryPath(settingsStore.settings.xray_binary_path);
      }
      if (settingsStore.settings.app_port !== undefined) {
        setAppPort(settingsStore.settings.app_port);
      }
      if (settingsStore.settings.open_browser !== undefined) {
        setOpenBrowser(settingsStore.settings.open_browser);
      }
      if (settingsStore.settings.hwid_enabled !== undefined) {
        setHwidEnabled(settingsStore.settings.hwid_enabled === 'true');
      }
      if (settingsStore.settings.custom_system_params !== undefined) {
        setCustomSystemParams(settingsStore.settings.custom_system_params);
      }
      if (settingsStore.settings.hwid_value !== undefined) {
        setHwidValue(settingsStore.settings.hwid_value);
      }
      if (settingsStore.settings.device_os !== undefined) {
        setDeviceOs(settingsStore.settings.device_os);
      }
      if (settingsStore.settings.device_model !== undefined) {
        setDeviceModel(settingsStore.settings.device_model);
      }
      if (settingsStore.settings.device_os_version !== undefined) {
        setDeviceOsVersion(settingsStore.settings.device_os_version);
      }
    }
  }, [settingsStore.settings]);

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    settingsStore.update({
      xray_binary_path: binaryPath.trim(),
      app_port: appPort.trim(),
      open_browser: openBrowser,
      hwid_enabled: hwidEnabled ? 'true' : 'false',
      custom_system_params: customSystemParams.trim(),
    });
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>Application Settings</h1>
          <p>Configure paths, network ports, and startup behaviors.</p>
        </div>
      </div>

      <div className="panel" style={{ maxWidth: '800px' }}>
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-sliders"><line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/><line x1="2" x2="6" y1="14" y2="14"/><line x1="10" x2="14" y1="8" y2="8"/><line x1="18" x2="22" y1="16" y2="16"/></svg>
            System Preferences
          </h2>
        </div>

        <form onSubmit={handleSave}>
          <div className="form-group">
            <label className="form-label">XRay Binary Path</label>
            <input
              type="text"
              className="form-input"
              value={binaryPath}
              onChange={(e) => setBinaryPath(e.target.value)}
              placeholder="e.g. C:\tools\xray.exe or /usr/local/bin/xray"
              required
            />
            <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)', marginTop: '4px' }}>
              Absolute path to the executable XRay core binary on this system.
            </span>
          </div>

          <div className="form-group" style={{ marginTop: '24px' }}>
            <label className="form-label">Web Server Port</label>
            <input
              type="text"
              className="form-input"
              value={appPort}
              onChange={(e) => setAppPort(e.target.value)}
              placeholder="7878"
              required
            />
            <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)', marginTop: '4px' }}>
              The port that this application's API server and Web UI will bind to. <strong>Requires a restart of the backend process to apply.</strong>
            </span>
          </div>

          <div className="form-group" style={{ marginTop: '24px' }}>
            <label className="form-label">Open Browser on Launch</label>
            <select
              className="form-select"
              value={openBrowser}
              onChange={(e) => setOpenBrowser(e.target.value)}
            >
              <option value="true">Yes, automatically open UI in browser</option>
              <option value="false">No, start silently in background</option>
            </select>
            <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)', marginTop: '4px' }}>
              Whether the Rust background process should automatically trigger a system browser opening when starting.
            </span>
          </div>

          <div className="form-group" style={{ marginTop: '24px', display: 'flex', flexDirection: 'column', gap: '8px' }}>
            <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer', fontWeight: 500, fontSize: '0.95rem' }}>
              <input
                type="checkbox"
                checked={hwidEnabled}
                onChange={(e) => setHwidEnabled(e.target.checked)}
                style={{ cursor: 'pointer', width: '16px', height: '16px' }}
              />
              Enable sending HWID, device model, and OS version when updating subscription*
            </label>
            <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>
              If enabled, custom identification headers will be sent during subscription fetch request to allow the proxy server to enforce device limits.
            </span>
          </div>

          {hwidEnabled && (
            <div style={{
              marginTop: '12px',
              padding: '16px',
              background: 'rgba(255, 255, 255, 0.02)',
              border: '1px solid var(--border-light)',
              borderRadius: 'var(--radius-md)',
              fontSize: '0.85rem',
              color: 'var(--text-secondary)',
              fontFamily: 'var(--font-mono)',
              lineHeight: '1.6',
              position: 'relative'
            }}>
              <div style={{ position: 'absolute', top: '10px', right: '12px', fontSize: '0.7rem', color: 'var(--accent-primary)', fontWeight: 600 }}>AUTO-DETECTED SYSTEM DATA</div>
              <div>HWID={hwidValue || 'Generating...'}</div>
              <div>OS={deviceOs || 'Unknown'}</div>
              <div>OS Version={deviceOsVersion || 'Unknown'}</div>
              <div>Model={deviceModel || 'Unknown'}</div>
            </div>
          )}

          <div className="form-group" style={{ marginTop: '24px' }}>
            <label className="form-label">Custom System Parameters (optional)*</label>
            <input
              type="text"
              className="form-input"
              value={customSystemParams}
              onChange={(e) => setCustomSystemParams(e.target.value)}
              placeholder="hwid=custom_value,os=custom_os"
            />
            <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)', marginTop: '4px' }}>
              Comma-separated key-value overrides for headers. Supported keys: <code>hwid</code>, <code>os</code>, <code>model</code>, <code>os_version</code>.
            </span>
          </div>

          <div style={{ marginTop: '32px', display: 'flex', justifyContent: 'flex-end' }}>
            <button type="submit" className="btn btn-primary" disabled={settingsStore.loading}>
              {settingsStore.loading ? 'Saving...' : 'Save Settings'}
            </button>
          </div>

        </form>
      </div>

      <div className="panel" style={{ maxWidth: '800px', borderLeft: '4px solid var(--accent-secondary)' }}>
        <h3 style={{ fontSize: '1rem', fontWeight: 600, marginBottom: '8px' }}>About vibeproxy</h3>
        <p style={{ fontSize: '0.9rem', color: 'var(--text-secondary)', lineHeight: 1.5 }}>
          vibeproxy is a local, lightweight proxy client controller built with Rust (Axum, SQLx SQLite) and React/TypeScript. 
          It orchestrates multi-outbound chained XRay configurations using customizable Handlebars templates.
        </p>
        <div style={{ marginTop: '12px', fontSize: '0.8rem', color: 'var(--text-muted)', display: 'flex', gap: '24px' }}>
          <span>Version: <strong>v0.1.0</strong></span>
          <span>Environment: <strong>Production (Localhost)</strong></span>
          <span>Database: <strong>SQLite 3</strong></span>
        </div>
      </div>
    </div>
  );
});
