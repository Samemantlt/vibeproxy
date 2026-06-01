import React, { useState, useContext } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from './stores/RootStore';

// Page imports
import { Sessions } from './pages/Sessions';
import { Subscriptions } from './pages/Subscriptions';
import { Profiles } from './pages/Profiles';
import { Inbounds } from './pages/Inbounds';
import { Templates } from './pages/Templates';
import { Settings } from './pages/Settings';

export const App: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const [activeTab, setActiveTab] = useState('sessions');

  const renderContent = () => {
    switch (activeTab) {
      case 'sessions':
        return <Sessions />;
      case 'subscriptions':
        return <Subscriptions />;
      case 'profiles':
        return <Profiles setActiveTab={setActiveTab} />;
      case 'inbounds':
        return <Inbounds />;
      case 'templates':
        return <Templates />;
      case 'settings':
        return <Settings />;
      default:
        return <Sessions />;
    }
  };

  return (
    <div className="app-container">
      {/* Sidebar Navigation */}
      <aside className="sidebar">
        <div className="sidebar-brand">
          <div className="sidebar-logo">v</div>
          <span className="sidebar-title">vibeproxy</span>
        </div>

        <nav className="sidebar-nav">
          <button
            className={`sidebar-link ${activeTab === 'sessions' ? 'active' : ''}`}
            onClick={() => setActiveTab('sessions')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-activity"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>
            Tunnels (Sessions)
          </button>
          
          <button
            className={`sidebar-link ${activeTab === 'subscriptions' ? 'active' : ''}`}
            onClick={() => setActiveTab('subscriptions')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-rss"><path d="M4 11a9 9 0 0 1 9 9"/><path d="M4 4a16 16 0 0 1 16 16"/><circle cx="5" cy="19" r="1"/></svg>
            Subscriptions
          </button>

          <button
            className={`sidebar-link ${activeTab === 'profiles' ? 'active' : ''}`}
            onClick={() => setActiveTab('profiles')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-globe"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>
            Proxies (Profiles)
          </button>

          <button
            className={`sidebar-link ${activeTab === 'inbounds' ? 'active' : ''}`}
            onClick={() => setActiveTab('inbounds')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-settings-2"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></svg>
            Inbound Ports
          </button>

          <button
            className={`sidebar-link ${activeTab === 'templates' ? 'active' : ''}`}
            onClick={() => setActiveTab('templates')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-code-2"><path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/></svg>
            Config Templates
          </button>

          <button
            className={`sidebar-link ${activeTab === 'settings' ? 'active' : ''}`}
            onClick={() => setActiveTab('settings')}
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-sliders"><line x1="4" x2="4" y1="21" y2="14"/><line x1="4" x2="4" y1="10" y2="3"/><line x1="12" x2="12" y1="21" y2="12"/><line x1="12" x2="12" y1="8" y2="3"/><line x1="20" x2="20" y1="21" y2="16"/><line x1="20" x2="20" y1="12" y2="3"/><line x1="2" x2="6" y1="14" y2="14"/><line x1="10" x2="14" y1="8" y2="8"/><line x1="18" x2="22" y1="16" y2="16"/></svg>
            Settings
          </button>
        </nav>

        <div className="sidebar-footer">
          <div className="ws-badge">
            <span className={`ws-indicator ${store.wsConnected ? 'connected' : 'disconnected'}`}></span>
            {store.wsConnected ? 'Event Stream Connected' : 'Event Stream Reconnecting...'}
          </div>
        </div>
      </aside>

      {/* Main Content Area */}
      {renderContent()}

      {/* Global Notifications / Toast Center */}
      <div className="notification-container">
        {store.notifications.map((n) => (
          <div key={n.id} className={`notification notification-${n.type}`}>
            <span style={{ marginRight: '16px', fontSize: '0.9rem' }}>{n.message}</span>
            <button className="notification-close" onClick={() => store.removeNotification(n.id)}>
              ✕
            </button>
          </div>
        ))}
      </div>
    </div>
  );
});
