import React, { useContext, useEffect, useState } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';
import { Template } from '../api/client';

export const Templates: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const { templateStore, profileStore, inboundStore } = store;

  const [activeTemplate, setActiveTemplate] = useState<Template | null>(null);
  const [isCreating, setIsCreating] = useState(false);

  // Edit form state
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [body, setBody] = useState('');

  // Preview state
  const [previewResult, setPreviewResult] = useState<{ rendered: string; valid_json: boolean } | null>(null);
  const [isPreviewLoading, setIsPreviewLoading] = useState(false);

  useEffect(() => {
    templateStore.fetchAll();
    profileStore.fetchAll();
    inboundStore.fetchAll();
  }, [templateStore, profileStore, inboundStore]);

  // Set the first template as active on load
  useEffect(() => {
    if (templateStore.templates.length > 0 && !activeTemplate && !isCreating) {
      handleSelectTemplate(templateStore.templates[0]);
    }
  }, [templateStore.templates, activeTemplate, isCreating]);

  const handleSelectTemplate = (tpl: Template) => {
    setActiveTemplate(tpl);
    setName(tpl.name);
    setDescription(tpl.description || '');
    setBody(tpl.body);
    setIsCreating(false);
    setPreviewResult(null);
  };

  const handleStartCreate = () => {
    setIsCreating(true);
    setActiveTemplate(null);
    setName('');
    setDescription('');
    setBody(`{\n  "log": { "loglevel": "warning" },\n  "inbounds": [\n    {{#each inbounds}}\n    {\n      "tag": "in-{{this.type}}-{{this.port}}",\n      "port": {{this.port}},\n      "listen": "{{this.bind}}",\n      "protocol": "{{this.type}}",\n      "settings": {}\n    }{{#unless @last}},{{/unless}}\n    {{/each}}\n  ],\n  "outbounds": [\n    {{#each outbounds}}\n    {\n      "tag": "{{this.tag}}",\n      "protocol": "vless",\n      "settings": {\n        "vnext": [{\n          "address": "{{this.address}}",\n          "port": {{this.port}},\n          "users": [{ "id": "{{this.uuid}}", "encryption": "none" }]\n        }]\n      }\n    }{{#unless @last}},{{/unless}}\n    {{/each}}\n  ]\n}`);
    setPreviewResult(null);
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !body.trim()) return;

    if (isCreating) {
      await templateStore.create(name, description, body);
      // Re-fetch and select the newly created template
      await templateStore.fetchAll();
      const newTpl = templateStore.templates.find(t => t.name === name);
      if (newTpl) handleSelectTemplate(newTpl);
      setIsCreating(false);
    } else if (activeTemplate) {
      await templateStore.update(activeTemplate.id, name, description, body);
      await templateStore.fetchAll();
      const updated = templateStore.templates.find(t => t.id === activeTemplate.id);
      if (updated) handleSelectTemplate(updated);
    }
  };

  const handlePreview = async () => {
    const tplId = activeTemplate?.id;
    if (!tplId && !isCreating) return;

    // Use current selections from profileStore and inboundStore
    if (profileStore.selectedProfileIds.length === 0) {
      store.addNotification('info', 'Please select at least one outbound profile from the "Profiles" tab to preview rendering.');
      return;
    }
    if (inboundStore.selectedInboundIds.length === 0) {
      store.addNotification('info', 'Please select at least one inbound endpoint from the "Inbounds" tab to preview rendering.');
      return;
    }

    setIsPreviewLoading(true);
    try {
      let res;
      if (isCreating) {
        // To preview a non-saved template, we create a temporary one, or just save it first. 
        // We'll warn the user they must save to preview, or we can use the first built-in template as placeholder.
        // Actually, the API requires a template ID. So we tell them to save first.
        store.addNotification('info', 'Please save your template first to run previews.');
        setIsPreviewLoading(false);
        return;
      } else if (activeTemplate) {
        res = await templateStore.preview(activeTemplate.id, inboundStore.selectedInboundIds, profileStore.selectedProfileIds);
        setPreviewResult(res as any);
      }
    } catch (e) {
      // Handled by store
    } finally {
      setIsPreviewLoading(false);
    }
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>XRay Config Templates</h1>
          <p>Create and customize Handlebars-based JSON configs for your proxy sessions.</p>
        </div>
        <button className="btn btn-primary" onClick={handleStartCreate}>
          Create New Template
        </button>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '300px 1fr', gap: '32px', alignItems: 'start' }}>
        
        {/* Left Side: Template List */}
        <div className="panel" style={{ padding: '16px' }}>
          <h3 style={{ fontSize: '1rem', fontWeight: 600, marginBottom: '16px', paddingLeft: '8px' }}>Available Templates</h3>
          <div style={{ display: 'flex', flexDirection: 'column', gap: '8px' }}>
            {templateStore.templates.map(tpl => {
              const isActive = activeTemplate?.id === tpl.id;
              return (
                <div
                  key={tpl.id}
                  onClick={() => handleSelectTemplate(tpl)}
                  style={{
                    padding: '12px 16px',
                    borderRadius: 'var(--radius-md)',
                    cursor: 'pointer',
                    background: isActive ? 'var(--bg-active)' : 'transparent',
                    border: isActive ? '1px solid var(--border-light)' : '1px solid transparent',
                    transition: 'all 0.2s ease',
                  }}
                  className="template-item-hover"
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                    <span style={{ fontWeight: 600, fontSize: '0.95rem' }}>{tpl.name}</span>
                    {tpl.is_builtin && <span className="badge badge-success" style={{ fontSize: '0.65rem', padding: '2px 6px' }}>Built-in</span>}
                  </div>
                  <div style={{ fontSize: '0.8rem', color: 'var(--text-secondary)', marginTop: '4px', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                    {tpl.description || 'No description'}
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Right Side: Template Editor / Viewer */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: '24px' }}>
          {(activeTemplate || isCreating) && (
            <div className="panel">
              <div className="panel-header">
                <h2 className="panel-title">
                  <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-code-2"><path d="m18 16 4-4-4-4"/><path d="m6 8-4 4 4 4"/><path d="m14.5 4-5 16"/></svg>
                  {isCreating ? 'Create New Template' : `Template: ${activeTemplate?.name}`}
                </h2>
                {!isCreating && activeTemplate?.is_builtin && (
                  <span className="badge badge-warning">Read-Only</span>
                )}
              </div>

              <form onSubmit={handleSave}>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '16px' }}>
                  <div className="form-group">
                    <label className="form-label">Name</label>
                    <input
                      type="text"
                      className="form-input"
                      value={name}
                      onChange={(e) => setName(e.target.value)}
                      disabled={!isCreating && activeTemplate?.is_builtin}
                      placeholder="e.g. VLESS with custom routing"
                      required
                    />
                  </div>
                  <div className="form-group">
                    <label className="form-label">Description</label>
                    <input
                      type="text"
                      className="form-input"
                      value={description}
                      onChange={(e) => setDescription(e.target.value)}
                      disabled={!isCreating && activeTemplate?.is_builtin}
                      placeholder="Short description of what this template sets up"
                    />
                  </div>
                </div>

                <div className="form-group">
                  <label className="form-label">Handlebars JSON Body</label>
                  <div className="editor-container">
                    <div className="editor-header">
                      <span style={{ fontSize: '0.8rem', color: 'var(--text-muted)' }}>JSON + Handlebars Syntax</span>
                      <div style={{ display: 'flex', gap: '8px' }}>
                        <button
                          type="button"
                          className="btn btn-secondary"
                          style={{ padding: '4px 10px', fontSize: '0.75rem' }}
                          onClick={handlePreview}
                          disabled={isCreating}
                        >
                          {isPreviewLoading ? 'Rendering...' : 'Test Render'}
                        </button>
                      </div>
                    </div>
                    <textarea
                      className="editor-textarea"
                      value={body}
                      onChange={(e) => setBody(e.target.value)}
                      disabled={!isCreating && activeTemplate?.is_builtin}
                      required
                    />
                  </div>
                </div>

                <div style={{ display: 'flex', justifyContent: 'flex-between', marginTop: '24px' }}>
                  {!isCreating && !activeTemplate?.is_builtin && (
                    <button
                      type="button"
                      className="btn btn-danger"
                      onClick={() => {
                        if (confirm(`Are you sure you want to delete template "${activeTemplate?.name}"?`)) {
                          templateStore.delete(activeTemplate!.id);
                          setActiveTemplate(null);
                        }
                      }}
                    >
                      Delete Template
                    </button>
                  )}
                  <div style={{ display: 'flex', gap: '12px', marginLeft: 'auto' }}>
                    {isCreating && (
                      <button type="button" className="btn btn-secondary" onClick={() => handleSelectTemplate(templateStore.templates[0])}>
                        Cancel
                      </button>
                    )}
                    {(!activeTemplate?.is_builtin || isCreating) && (
                      <button type="submit" className="btn btn-primary">
                        {isCreating ? 'Create Template' : 'Save Changes'}
                      </button>
                    )}
                  </div>
                </div>
              </form>
            </div>
          )}

          {/* Config Preview Results */}
          {previewResult && (
            <div className="panel" style={{ borderLeft: `4px solid ${previewResult.valid_json ? 'var(--color-success)' : 'var(--color-error)'}` }}>
              <div className="panel-header">
                <h3 className="panel-title">
                  Preview Render Output
                </h3>
                <span className={`badge ${previewResult.valid_json ? 'badge-success' : 'badge-error'}`}>
                  {previewResult.valid_json ? 'Valid XRay JSON' : 'Invalid JSON Syntax'}
                </span>
              </div>
              <p style={{ fontSize: '0.85rem', color: 'var(--text-secondary)', marginBottom: '12px' }}>
                Context: {inboundStore.selectedInboundIds.length} inbounds & {profileStore.selectedProfileIds.length} outbounds currently selected.
              </p>
              <pre
                style={{
                  background: '#06060a',
                  color: '#a1a1aa',
                  padding: '16px',
                  borderRadius: 'var(--radius-md)',
                  fontFamily: 'var(--font-mono)',
                  fontSize: '0.85rem',
                  overflowX: 'auto',
                  maxHeight: '300px',
                  border: '1px solid var(--border-light)'
                }}
              >
                {previewResult.rendered}
              </pre>
            </div>
          )}
        </div>
      </div>
    </div>
  );
});
