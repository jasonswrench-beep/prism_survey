import { StrictMode, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './styles.css';
import { demoEpoch, onDemoRemount, startDemo } from './demo';

// OpenStage Studio's demo mode, only when the window was started with its flags (demo.ts).
startDemo();

/** The App, drawn afresh each time demo mode loads a stage (outside demo mode the number never changes). */
function Root() {
  const [epoch, setEpoch] = useState(demoEpoch());
  useEffect(() => onDemoRemount(setEpoch), []);
  return <App key={epoch} />;
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Root />
  </StrictMode>,
);
