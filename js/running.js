// Puts the running levels Gauntlet (2), Cyclops (8) and Torment (10) into the menus; they need the user's ENG3.DLL.
(function (root) {
'use strict';
const node = typeof module !== 'undefined', { CHECK } = node ? require('./run.js') : root.HercRun, { Run } = node ? require('./runner.js') : root.HercRunner, { Tables } = node ? require('./engine.js') : root.HercGame, { Palette } = node ? require('./herc.js') : root.Herc, menu = node ? require('./menu.js') : root.HercMenu, LEVELS = [2, 8, 10];
if (node) for (const n of LEVELS) require('./run' + n + '.js');
const without = (f, n) => ({ level: n, stat: {}, sounds: [], speech: 0, pal: new Palette(f.arc.get('O:\\GAUNTLET\\MAP_PSX.CIF')), draw: () => new Uint8Array(76800), update() { if (f.tape) { this.stat.over = 'Game over'; return; } f.next(n); f.note = 'Gauntlet, Cyclops and Torment need ENG3.DLL and were left out.'; } }); // stands in for a level that cannot run and goes on to the next one
if (menu.LEVELS) for (const n of LEVELS) menu.LEVELS[n] = f => f.eng3 ? Object.assign(new Run(f.arc, new Tables(f.eng3, CHECK), n, f.difficulty), { born() { f.dark = 0; f.dim = 8; } }) : without(f, n); // born: Flow sees a new life by the count of deaths, which the cheat stops
if (node) module.exports = { Run, CHECK };
})(this);
