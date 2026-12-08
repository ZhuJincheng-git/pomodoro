import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { App } from '@/App';
import { CelebrationOverlay } from '@/components/celebration/CelebrationOverlay';

import '@/styles/tokens.css';
import '@/styles/base.css';
import '@/styles/shell.css';
import '@/styles/ui.css';
import '@/styles/timer.css';

const container = document.getElementById('root');
if (!container) {
  throw new Error('Root container #root is missing from index.html');
}

const celebrationWindow = new URLSearchParams(window.location.search).get('celebration') === '1';

createRoot(container).render(
  <StrictMode>{celebrationWindow ? <CelebrationOverlay /> : <App />}</StrictMode>,
);
