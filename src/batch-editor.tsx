import React, {useState} from 'react';

type Entry = {name: string; category: string; gameCategory?: string; icon?: string};
type Application = Entry & {path: string};
type Website = Entry & {url: string};
export function batchRowKey(entry: Application | Website, index: number): string {
  return `${index}:${'url' in entry ? entry.url : entry.path}`;
}
export type BatchScope = 'Applications & games' | 'Websites';
export type BatchEdit = {
  category?: string;
  gameCategory?: string;
  icon?: string;
};
export type BatchOperation = {type: 'edit'; changes: BatchEdit} | {type: 'delete'} | {type: 'refresh'};
type Props = {
  profile: string;
  apps: Application[];
  sites: Website[];
  categories: string[];
  gameCategories: string[];
  siteCategories: string[];
  pickIcon: (scope: BatchScope) => Promise<string | null>;
  apply: (scope: BatchScope, selected: Set<string>, operation: BatchOperation) => Promise<number>;
};

export function BatchEditor({profile, apps, sites, categories, gameCategories, siteCategories, pickIcon, apply}: Props) {
  const [scope, setScope] = useState<BatchScope>('Applications & games');
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState(new Set<string>());
  const [changes, setChanges] = useState<BatchEdit>({});
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState('');
  const websites = scope === 'Websites';
  const entries = websites ? sites : apps;
  const idFor = (entry: Application | Website) => 'url' in entry ? entry.url : entry.path;
  const needle = query.trim().toLowerCase();
  const rows = entries.map((entry, index) => ({entry, id: idFor(entry), key: batchRowKey(entry, index)}));
  const visible = rows.filter(({entry, id}) => [entry.name, entry.category, entry.gameCategory, id]
    .some(value => value?.toLowerCase().includes(needle)));
  const active = new Set(rows.map(row => row.key).filter(key => selected.has(key)));
  const hasChanges = changes.category !== undefined || changes.icon !== undefined;

  const run = async (operation: BatchOperation) => {
    if (!active.size || busy) return;
    if (operation.type === 'delete' && !window.confirm(`Remove ${active.size} selected entries from ${websites ? 'Websites' : profile}?`)) return;
    setBusy(true);
    setMessage('');
    try {
      const count = await apply(scope, active, operation);
      if (operation.type === 'delete') setSelected(new Set());
      if (operation.type === 'edit') setChanges({});
      const verb = operation.type === 'delete' ? 'Removed' : operation.type === 'refresh' ? 'Refreshed icons for' : 'Updated';
      setMessage(`${verb} ${count} ${count === 1 ? 'entry' : 'entries'}.`);
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  };

  const chooseIcon = async () => {
    setBusy(true);
    try {
      const icon = await pickIcon(scope);
      if (icon) setChanges(current => ({...current, icon}));
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  };

  return <section className="batch-editor">
    <h2>Batch editor</h2>
    <fieldset disabled={busy}>
      <div className="line">
        <label>Items <select value={scope} onChange={event => {
          setScope(event.target.value as BatchScope);
          setSelected(new Set());
          setChanges({});
          setQuery('');
          setMessage('');
        }}>
          <option>Applications &amp; games</option><option>Websites</option>
        </select></label>
        {!websites && <span>Profile: {profile}</span>}
        <input aria-label="Filter entries" placeholder="Filter by name, category or path" value={query}
          onChange={event => setQuery(event.target.value)}/>
      </div>
      <div className="line">
        <button disabled={!visible.length} onClick={() => setSelected(current => new Set([...current, ...visible.map(row => row.key)]))}>Select all matching</button>
        <button disabled={!active.size} onClick={() => setSelected(new Set())}>Clear selection</button>
        <span>{active.size} selected</span>
      </div>
      <ul aria-label="Batch entries">
        {visible.map(({entry, id, key}) => {
          return <li key={key}><label>
            <input type="checkbox" checked={selected.has(key)} onChange={event => {
              const checked = event.target.checked;
              setSelected(current => {
                const next = new Set(current);
                if (checked) next.add(key);
                else next.delete(key);
                return next;
              });
            }}/>
            <span><strong>{entry.name}</strong><small title={id}>{id}</small></span>
            <span>{entry.category}{entry.category === 'Games' && entry.gameCategory ? ` / ${entry.gameCategory}` : ''}</span>
          </label></li>;
        })}
        {!visible.length && <li>No matching entries.</li>}
      </ul>
      <div className="line">
        <label>Move to category <select value={changes.category ?? ''} onChange={event => {
          const category = event.target.value || undefined;
          setChanges(current => ({...current, category, gameCategory: category === 'Games' ? 'Uncategorized' : undefined}));
        }}>
          <option value="">Leave unchanged</option>
          {(websites ? siteCategories : categories).map(category => <option key={category}>{category}</option>)}
        </select></label>
        {!websites && changes.category === 'Games' && <label>Game category <select value={changes.gameCategory}
          onChange={event => setChanges({...changes, gameCategory: event.target.value})}>
          {gameCategories.map(category => <option key={category}>{category}</option>)}
        </select></label>}
      </div>
      <div className="line">
        <button onClick={chooseIcon}>Choose shared icon</button>
        <button onClick={() => setChanges({...changes, icon: ''})}>{websites ? 'Use cached website icons' : 'Use original icons'}</button>
        <button disabled={changes.icon === undefined} onClick={() => setChanges({...changes, icon: undefined})}>Leave icons unchanged</button>
        {changes.icon !== undefined && <span className="batch-icon-path" title={changes.icon}>
          {changes.icon || (websites ? 'Cached website icon' : 'Original icon')}
        </span>}
      </div>
      <div className="line">
        <button disabled={!active.size || !hasChanges} onClick={() => run({type: 'edit', changes})}>Apply changes</button>
        {!websites && <button disabled={!active.size} onClick={() => run({type: 'refresh'})}>Refresh selected icons</button>}
        <button disabled={!active.size} onClick={() => run({type: 'delete'})}>Delete selected entries</button>
      </div>
    </fieldset>
    <p role="status">{busy ? 'Working…' : message}</p>
  </section>;
}
