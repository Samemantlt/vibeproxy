import React, { useContext, useEffect, useState, useRef } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';
import { SessionDetail } from '../api/client';

export const Sessions: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const { sessionStore, profileStore, inboundStore, templateStore } = store;

  // Wizard visibility & step state
  const [isWizardOpen, setIsWizardOpen] = useState(false);
  const [wizardStep, setWizardStep] = useState(1);
  const [sessionName, setSessionName] = useState('');
  const [selectedTemplateId, setSelectedTemplateId] = useState('');

  // Selected session for logs panel and config inspection
  const [focusedSessionId, setFocusedSessionId] = useState<string | null>(null);
  const [inspectingConfig, setInspectingConfig] = useState<string | null>(null);
  const [inspectedConfigJson, setInspectedConfigJson] = useState<string>('');

  const logEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    sessionStore.fetchAll();
    profileStore.fetchAll();
    inboundStore.fetchAll();
    templateStore.fetchAll();
  }, [sessionStore, profileStore, inboundStore, templateStore]);

  // Set default template once loaded
  useEffect(() => {
    if (templateStore.templates.length > 0 && !selectedTemplateId) {
      setSelectedTemplateId(templateStore.templates[0].id);
    }
  }, [templateStore.templates, selectedTemplateId]);

  // Handle auto-scroll inside log viewer when new log lines arrive
  const activeLogs = focusedSessionId ? (sessionStore.logBuffers.get(focusedSessionId) || []) : [];
  useEffect(() => {
    if (logEndRef.current) {
      logEndRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [activeLogs.length]);

  const handleOpenWizard = () => {
    setWizardStep(1);
    setSessionName('');
    // Keep profile selections if any, otherwise reset
    setIsWizardOpen(true);
  };

  const handleStartSession = async () => {
    if (!selectedTemplateId) {
      store.addNotification('error', 'Please select a configuration template.');
      return;
    }
    if (inboundStore.selectedInboundIds.length === 0) {
      store.addNotification('error', 'Please select at least one inbound endpoint.');
      return;
    }
    if (profileStore.selectedProfileIds.length === 0) {
      store.addNotification('error', 'Please select at least one outbound profile.');
      return;
    }

    try {
      const session = await sessionStore.startSession(
        selectedTemplateId,
        inboundStore.selectedInboundIds,
        profileStore.selectedProfileIds,
        sessionName.trim() || undefined
      );
      setIsWizardOpen(false);
      // Auto focus the logs of the newly started session
      setFocusedSessionId(session.id);
    } catch (e) {
      // Notification handled in store
    }
  };

  const handleInspectConfig = async (session: SessionDetail) => {
    try {
      const config = await sessionStore.inspectConfig(session.id);
      setInspectedConfigJson(JSON.stringify(config, null, 2));
      setInspectingConfig(session.name || session.id.substring(0, 8));
    } catch (e) {
      // Handled in store
    }
  };

  const formatDate = (timestamp: number) => {
    return new Date(timestamp * 1000).toLocaleString();
  };

  const getTemplateName = (id: string | null) => {
    if (!id) return '-';
    const t = templateStore.templates.find(item => item.id === id);
    return t ? t.name : 'Custom / Deleted';
  };

  const getProfileNames = (ids: string[]) => {
    if (ids.length === 0) return 'None';
    return ids.map(id => {
      const p = profileStore.profiles.find(item => item.id === id);
      return p ? p.name : 'Deleted';
    }).join(' → ');
  };

  const getInboundPorts = (ids: string[]) => {
    if (ids.length === 0) return 'None';
    return ids.map(id => {
      const i = inboundStore.inbounds.find(item => item.id === id);
      return i ? `${i.protocol.toUpperCase()}:${i.port}` : 'Deleted';
    }).join(', ');
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>Proxy Sessions</h1>
          <p>Monitor, control, and inspect running XRay instances.</p>
        </div>
        <button className="btn btn-primary" onClick={handleOpenWizard}>
          Start New Session
        </button>
      </div>

      {/* Grid of Sessions */}
      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-activity"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>
            Active & Historic Tunnels
          </h2>
          {sessionStore.loading && <span className="badge badge-info">Loading...</span>}
        </div>

        {sessionStore.sessions.length === 0 ? (
          <div style={{ textAlign: 'center', padding: '40px 0', color: 'var(--text-secondary)' }}>
            No sessions started yet. Click "Start New Session" above to compile a config and launch XRay.
          </div>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>Tunnel Name</th>
                <th>Status</th>
                <th>Inbound Ports</th>
                <th>Outbound Chain</th>
                <th>Template Used</th>
                <th>Started At</th>
                <th style={{ textAlign: 'right' }}>Actions</th>
              </tr>
            </thead>
            <tbody>
              {sessionStore.sessions.map((session) => {
                const isRunning = session.status === 'running';
                const isCrashed = session.status === 'crashed';
                
                let badgeClass = 'badge-secondary';
                if (isRunning) badgeClass = 'badge-success';
                else if (isCrashed) badgeClass = 'badge-error';

                return (
                  <tr key={session.id} style={focusedSessionId === session.id ? { backgroundColor: 'rgba(255, 255, 255, 0.02)' } : {}}>
                    <td style={{ fontWeight: 600 }}>{session.name || session.id.substring(0, 8)}</td>
                    <td>
                      <span className={`badge ${badgeClass}`} style={isRunning ? { boxShadow: '0 0 8px rgba(16, 185, 129, 0.3)' } : {}}>
                        {isRunning && <span className="ws-indicator connected" style={{ width: '6px', height: '6px', marginRight: '4px' }}></span>}
                        {session.status.toUpperCase()}
                      </span>
                    </td>
                    <td>{getInboundPorts(session.inbound_ids)}</td>
                    <td style={{ fontSize: '0.85rem', color: 'var(--text-secondary)' }}>
                      {getProfileNames(session.outbound_profile_ids)}
                    </td>
                    <td>{getTemplateName(session.template_id)}</td>
                    <td>{formatDate(session.started_at)}</td>
                    <td style={{ textAlign: 'right' }}>
                      <div style={{ display: 'inline-flex', gap: '8px', justifyContent: 'flex-end' }}>
                        <button
                          className={`btn ${focusedSessionId === session.id ? 'btn-primary' : 'btn-secondary'}`}
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => setFocusedSessionId(session.id)}
                        >
                          Logs
                        </button>
                        <button
                          className="btn btn-secondary"
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => handleInspectConfig(session)}
                        >
                          Config
                        </button>
                        {isRunning && (
                          <button
                            className="btn btn-danger"
                            style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                            onClick={() => sessionStore.stopSession(session.id)}
                          >
                            Stop
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>

      {/* Terminal logs panel */}
      {focusedSessionId && (() => {
        const activeSession = sessionStore.sessions.find(s => s.id === focusedSessionId);
        if (!activeSession) return null;

        return (
          <div className="panel" style={{ marginTop: '16px' }}>
            <div className="panel-header">
              <h2 className="panel-title">
                <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-terminal"><polyline points="4 17 10 11 4 5"/><line x1="12" x2="20" y1="19" y2="19"/></svg>
                Console Logs: {activeSession.name || activeSession.id.substring(0, 8)}
              </h2>
              <div style={{ display: 'flex', gap: '12px' }}>
                <button
                  className="btn btn-secondary"
                  style={{ padding: '4px 10px', fontSize: '0.75rem' }}
                  onClick={() => sessionStore.clearLogs(focusedSessionId)}
                >
                  Clear Buffer
                </button>
                <button
                  className="btn btn-secondary"
                  style={{ padding: '4px 10px', fontSize: '0.75rem' }}
                  onClick={() => setFocusedSessionId(null)}
                >
                  Close Console
                </button>
              </div>
            </div>
            
            <div className="log-viewer">
              <div className="log-viewer-lines">
                {activeLogs.length === 0 ? (
                  <div style={{ color: 'var(--text-muted)', fontStyle: 'italic', padding: '8px' }}>
                    No log lines captured yet. If the tunnel is running, logs from the XRay core subprocess will stream here in real time.
                  </div>
                ) : (
                  activeLogs.map((log, idx) => (
                    <div key={idx} className={`log-line ${log.stream}`}>
                      <span className="log-timestamp">[{log.timestamp}]</span>
                      <span className="log-content">{log.line}</span>
                    </div>
                  ))
                )}
                <div ref={logEndRef} />
              </div>
            </div>
          </div>
        );
      })()}

      {/* Start Session Wizard Modal */}
      {isWizardOpen && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ maxWidth: '750px' }}>
            <div className="modal-header">
              <h2 className="modal-title">Configure & Launch Proxy</h2>
              <button
                className="btn btn-secondary btn-icon"
                onClick={() => setIsWizardOpen(false)}
              >
                ✕
              </button>
            </div>

            {/* Steps indicator */}
            <div className="wizard-steps">
              <div className={`wizard-step ${wizardStep === 1 ? 'active' : ''} ${wizardStep > 1 ? 'completed' : ''}`}>
                <div className="wizard-step-num">1</div>
                <div className="wizard-step-label">Profiles</div>
              </div>
              <div className={`wizard-step ${wizardStep === 2 ? 'active' : ''} ${wizardStep > 2 ? 'completed' : ''}`}>
                <div className="wizard-step-num">2</div>
                <div className="wizard-step-label">Inbounds</div>
              </div>
              <div className={`wizard-step ${wizardStep === 3 ? 'active' : ''} ${wizardStep > 3 ? 'completed' : ''}`}>
                <div className="wizard-step-num">3</div>
                <div className="wizard-step-label">Template</div>
              </div>
              <div className={`wizard-step ${wizardStep === 4 ? 'active' : ''}`}>
                <div className="wizard-step-num">4</div>
                <div className="wizard-step-label">Review</div>
              </div>
            </div>

            {/* Wizard Content */}
            <div style={{ minHeight: '300px', padding: '8px 0' }}>
              
              {/* Step 1: Outbound Chaining */}
              {wizardStep === 1 && (
                <div>
                  <h3 style={{ marginBottom: '12px' }}>1. Assemble Outbound Chain</h3>
                  <p style={{ color: 'var(--text-secondary)', fontSize: '0.85rem', marginBottom: '16px' }}>
                    Select one or more parsed VLESS endpoints to act as the destination outbounds. If multiple are selected, they will be chained sequentially.
                  </p>
                  
                  {profileStore.profiles.length === 0 ? (
                    <div style={{ textAlign: 'center', color: 'var(--text-muted)', padding: '24px' }}>
                      No VLESS profiles loaded. Please configure and refresh a Subscription link first.
                    </div>
                  ) : (
                    <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '20px' }}>
                      
                      {/* Left: Checkbox list */}
                      <div style={{ border: '1px solid var(--border-light)', borderRadius: 'var(--radius-md)', padding: '12px', maxHeight: '220px', overflowY: 'auto' }}>
                        <h4 style={{ fontSize: '0.85rem', marginBottom: '8px', color: 'var(--text-muted)' }}>All VLESS Endpoints</h4>
                        {profileStore.profiles.map(p => {
                          const isSelected = profileStore.selectedProfileIds.includes(p.id);
                          return (
                            <label key={p.id} style={{ display: 'flex', alignItems: 'center', gap: '8px', padding: '6px 8px', cursor: 'pointer', borderRadius: '4px' }} className="template-item-hover">
                              <input
                                type="checkbox"
                                checked={isSelected}
                                onChange={() => profileStore.toggleProfileSelection(p.id)}
                              />
                              <span style={{ fontSize: '0.9rem', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                                {p.name || `${p.address}:${p.port}`}
                              </span>
                            </label>
                          );
                        })}
                      </div>

                      {/* Right: Chain Ordering */}
                      <div style={{ border: '1px solid var(--border-light)', borderRadius: 'var(--radius-md)', padding: '12px', maxHeight: '220px', overflowY: 'auto' }}>
                        <h4 style={{ fontSize: '0.85rem', marginBottom: '8px', color: 'var(--text-muted)' }}>Ordered Hop Chain</h4>
                        {profileStore.selectedProfileIds.length === 0 ? (
                          <div style={{ fontSize: '0.85rem', color: 'var(--text-muted)', fontStyle: 'italic', padding: '16px 0', textAlign: 'center' }}>
                            Select checkboxes on the left.
                          </div>
                        ) : (
                          <div className="chain-list">
                            {profileStore.selectedProfileIds.map((id, index) => {
                              const p = profileStore.profiles.find(item => item.id === id);
                              return (
                                <div key={id} className="chain-item" style={{ padding: '6px 12px' }}>
                                  <div className="chain-item-details">
                                    <span className="chain-item-index">#{index + 1}</span>
                                    <span style={{ fontSize: '0.85rem', fontWeight: 600 }}>{p?.name || 'Unnamed'}</span>
                                  </div>
                                  <div className="chain-item-actions">
                                    <button
                                      className="btn btn-secondary btn-icon"
                                      style={{ padding: '2px 4px' }}
                                      onClick={() => profileStore.moveSelectedProfile(index, 'up')}
                                      disabled={index === 0}
                                    >
                                      ▲
                                    </button>
                                    <button
                                      className="btn btn-secondary btn-icon"
                                      style={{ padding: '2px 4px' }}
                                      onClick={() => profileStore.moveSelectedProfile(index, 'down')}
                                      disabled={index === profileStore.selectedProfileIds.length - 1}
                                    >
                                      ▼
                                    </button>
                                  </div>
                                </div>
                              );
                            })}
                          </div>
                        )}
                      </div>

                    </div>
                  )}
                </div>
              )}

              {/* Step 2: Choose Inbound Endpoints */}
              {wizardStep === 2 && (
                <div>
                  <h3 style={{ marginBottom: '12px' }}>2. Assign Local Inbounds</h3>
                  <p style={{ color: 'var(--text-secondary)', fontSize: '0.85rem', marginBottom: '16px' }}>
                    Select which local proxy listening ports (SOCKS/HTTP) will route traffic through this tunnel session.
                  </p>

                  {inboundStore.inbounds.length === 0 ? (
                    <div style={{ textAlign: 'center', color: 'var(--text-muted)', padding: '24px' }}>
                      No inbounds configured. Please create at least one inbound in the "Inbounds" tab first.
                    </div>
                  ) : (
                    <div style={{ display: 'flex', flexDirection: 'column', gap: '8px', maxHeight: '220px', overflowY: 'auto' }}>
                      {inboundStore.inbounds.map(i => {
                        const isSelected = inboundStore.selectedInboundIds.includes(i.id);
                        return (
                          <label key={i.id} style={{ display: 'flex', alignItems: 'center', gap: '12px', padding: '12px 16px', border: '1px solid var(--border-light)', borderRadius: 'var(--radius-md)', cursor: 'pointer' }} className="template-item-hover">
                            <input
                              type="checkbox"
                              checked={isSelected}
                              onChange={() => inboundStore.toggleInboundSelection(i.id)}
                            />
                            <div>
                              <div style={{ fontWeight: 600, fontSize: '0.95rem' }}>{i.label || `Inbound on Port ${i.port}`}</div>
                              <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: '2px' }}>
                                Protocol: <span style={{ textTransform: 'uppercase' }}>{i.protocol}</span> | Listen: {i.bind}:{i.port}
                              </div>
                            </div>
                          </label>
                        );
                      })}
                    </div>
                  )}
                </div>
              )}

              {/* Step 3: Choose Template */}
              {wizardStep === 3 && (
                <div>
                  <h3 style={{ marginBottom: '12px' }}>3. Pick Configuration Template</h3>
                  <p style={{ color: 'var(--text-secondary)', fontSize: '0.85rem', marginBottom: '16px' }}>
                    Select the Handlebars template context to build the final XRay JSON configuration structure.
                  </p>

                  <div style={{ display: 'flex', flexDirection: 'column', gap: '8px', maxHeight: '220px', overflowY: 'auto' }}>
                    {templateStore.templates.map(t => (
                      <label key={t.id} style={{ display: 'flex', alignItems: 'flex-start', gap: '12px', padding: '12px 16px', border: '1px solid var(--border-light)', borderRadius: 'var(--radius-md)', cursor: 'pointer' }} className="template-item-hover">
                        <input
                          type="radio"
                          name="wizard-template"
                          checked={selectedTemplateId === t.id}
                          onChange={() => setSelectedTemplateId(t.id)}
                          style={{ marginTop: '3px' }}
                        />
                        <div>
                          <div style={{ fontWeight: 600, fontSize: '0.95rem' }}>
                            {t.name} {t.is_builtin && <span className="badge badge-success" style={{ fontSize: '0.6rem', padding: '1px 5px', marginLeft: '6px' }}>Built-in</span>}
                          </div>
                          <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: '2px' }}>
                            {t.description || 'No description provided'}
                          </div>
                        </div>
                      </label>
                    ))}
                  </div>
                </div>
              )}

              {/* Step 4: Review and Naming */}
              {wizardStep === 4 && (
                <div>
                  <h3 style={{ marginBottom: '12px' }}>4. Name Session & Review</h3>
                  <p style={{ color: 'var(--text-secondary)', fontSize: '0.85rem', marginBottom: '20px' }}>
                    Assign a human name to distinguish this running instance, and review the compiled routing hops.
                  </p>

                  <div className="form-group" style={{ marginBottom: '24px' }}>
                    <label className="form-label">Session Name (optional)</label>
                    <input
                      type="text"
                      className="form-input"
                      value={sessionName}
                      onChange={(e) => setSessionName(e.target.value)}
                      placeholder="e.g. Work VPN / US-HK Cascade"
                    />
                  </div>

                  <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '16px', fontSize: '0.9rem', color: 'var(--text-secondary)', background: 'rgba(255,255,255,0.01)', border: '1px solid var(--border-light)', padding: '16px', borderRadius: 'var(--radius-md)' }}>
                    <div>
                      <div style={{ fontWeight: 600, color: 'var(--text-primary)', marginBottom: '4px' }}>Outbound Chaining:</div>
                      <div>{getProfileNames(profileStore.selectedProfileIds)}</div>
                    </div>
                    <div>
                      <div style={{ fontWeight: 600, color: 'var(--text-primary)', marginBottom: '4px' }}>Local Listen Ports:</div>
                      <div>{getInboundPorts(inboundStore.selectedInboundIds)}</div>
                    </div>
                    <div style={{ gridColumn: 'span 2', borderTop: '1px solid var(--border-light)', paddingTop: '12px', marginTop: '4px' }}>
                      <span style={{ fontWeight: 600, color: 'var(--text-primary)' }}>Rendering Template:</span> {getTemplateName(selectedTemplateId)}
                    </div>
                  </div>
                </div>
              )}

            </div>

            {/* Footer Navigation */}
            <div className="modal-footer">
              {wizardStep > 1 && (
                <button className="btn btn-secondary" onClick={() => setWizardStep(prev => prev - 1)}>
                  Back
                </button>
              )}
              
              {wizardStep < 4 ? (
                <button
                  className="btn btn-primary"
                  onClick={() => setWizardStep(prev => prev + 1)}
                  disabled={
                    (wizardStep === 1 && profileStore.selectedProfileIds.length === 0) ||
                    (wizardStep === 2 && inboundStore.selectedInboundIds.length === 0) ||
                    (wizardStep === 3 && !selectedTemplateId)
                  }
                >
                  Next Step
                </button>
              ) : (
                <button className="btn btn-primary" onClick={handleStartSession}>
                  Compile & Run Tunnel
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Config Inspector Modal */}
      {inspectingConfig && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ maxWidth: '800px' }}>
            <div className="modal-header">
              <h2 className="modal-title">Inspecting Config: {inspectingConfig}</h2>
              <button
                className="btn btn-secondary btn-icon"
                onClick={() => setInspectingConfig(null)}
              >
                ✕
              </button>
            </div>
            
            <p style={{ fontSize: '0.85rem', color: 'var(--text-secondary)', marginBottom: '12px' }}>
              Below is the exact JSON structure passed to the running XRay process.
            </p>

            <pre
              style={{
                background: '#06060a',
                color: '#a78bfa',
                padding: '20px',
                borderRadius: 'var(--radius-md)',
                fontFamily: 'var(--font-mono)',
                fontSize: '0.85rem',
                overflowY: 'auto',
                maxHeight: '400px',
                border: '1px solid var(--border-light)',
                whiteSpace: 'pre-wrap',
                wordBreak: 'break-all'
              }}
            >
              {inspectedConfigJson}
            </pre>

            <div className="modal-footer">
              <button className="btn btn-primary" onClick={() => setInspectingConfig(null)}>
                Done
              </button>
            </div>
          </div>
        </div>
      )}

    </div>
  );
});
