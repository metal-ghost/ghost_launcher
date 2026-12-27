import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import logo from './logo.png';
import './floating-top-bar.css';

const sections = ['Library', 'Games', 'Websites', 'Windows Tools'];

export function FloatingTopBar() {
  const [error, setError] = useState(false);

  async function select(action: string) {
    setError(false);
    try {
      await invoke('control_top_bar', { action });
    } catch {
      setError(true);
    }
  }

  return (
    <nav className="floating-top-bar" aria-label="Ghost Launcher">
      <div className="floating-top-bar-brand">
        <img src={logo} alt="" />
        <strong>ghost_launcher</strong>
      </div>
      <div className="floating-top-bar-tabs">
        {sections.map(section => (
          <button key={section} onClick={() => void select(section)}>{section}</button>
        ))}
      </div>
      <button title="Collapse launcher" aria-label="Collapse launcher" onClick={() => void select('collapse')}>−</button>
      <button title="Return to window" aria-label="Return to window" onClick={() => void select('close')}>×</button>
      {error && <span className="floating-top-bar-error" role="alert">Window unavailable</span>}
    </nav>
  );
}
