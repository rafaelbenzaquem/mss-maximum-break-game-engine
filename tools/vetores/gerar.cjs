/* Gera os vetores que provam que o porte em Rust dá os mesmos bits do protótipo em JavaScript.
   Uso: node tools/vetores/gerar.cjs <pasta do protótipo> <revisão do protótipo>
   Números de ponto flutuante são gravados em bits (hexadecimal), sem texto decimal no caminho. */
'use strict';
const {writeFileSync, mkdirSync} = require('node:fs');
const {join, resolve} = require('node:path');

const [source, revision] = process.argv.slice(2);
if (!source || !revision) { console.error('uso: node gerar.cjs <pasta do protótipo> <revisão>'); process.exit(1); }
const load = name => require(join(resolve(source), 'js', name));
const {STYLES, CLOTHS, ballsFor, createSetup} = load('bilhar-perfis.js');
const {STEP, newBall, moveBall, hitBalls, hitCushion, ballSpeed, cleanSpin, BilharFisica} = load('bilhar-fisica.js');
const {MesaGame} = load('bilhar-partida.js');
const GAMES = {bola8: load('sinuca-engine.js').SinucaGame, bola9: load('bola9-engine.js').Bola9Game,
    snooker: load('snooker-engine.js').SnookerGame, sinuca: load('sinuca-brasileira-engine.js').SinucaBrasileiraGame};

const view = new DataView(new ArrayBuffer(8));
const bits = value => { view.setFloat64(0, value); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const all = values => values.map(bits).join(' ');
const state = b => [b.x, b.y, b.vx, b.vy, b.wx, b.wy, b.wz];
const ids = list => list.length ? list.join(',') : '-';

function random(seed) {
    return () => {
        seed = (seed + 0x6d2b79f5) | 0;
        let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}

const combos = Object.entries(STYLES).flatMap(([style, {tables}]) => tables.flatMap(table =>
    ballsFor(style, table).flatMap(balls => Object.keys(CLOTHS).map(cloth => ({style, table, balls, cloth})))));
const header = `# Gerado por tools/vetores/gerar.cjs a partir do protótipo ${revision}. Não edite à mão.`;
const out = join(__dirname, '../../crates/mb-physics/tests/vetores');
mkdirSync(out, {recursive: true});
const save = (name, lines) => writeFileSync(join(out, name), [header, ...lines, ''].join('\n'));

/* ---------- Perfis e geometria ---------- */

function profileLines({style, table, balls, cloth}) {
    const s = createSetup(style, {table, balls, cloth}), {surface: f, cushion: c} = s;
    const lines = [`mesa ${style} ${table} ${balls} ${cloth}`,
        `medidas ${all([s.width, s.height, s.ballRadius, s.ballMass, s.ballRestitution, s.ballFriction, s.gravity, s.headX, s.footX])}`,
        `feltro ${all([f.slide, f.roll, f.spin, f.nap, c.restitution, c.friction, c.noseHeight])}`];
    if (cloth !== 'classico' || balls !== ballsFor(style, table)[0]) return lines;
    for (const g of s.segments) lines.push(`trecho ${all([g.x1, g.y1, g.x2, g.y2])} ${g.jaw ? 1 : 0}`);
    for (const p of s.posts) lines.push(`bico ${all([p.x, p.y, p.r])}`);
    for (const p of s.pockets) lines.push(`buraco ${all([p.x, p.y, p.r])}`);
    return lines;
}

/* ---------- Contas isoladas ---------- */

function loose(rng, id = 0) {
    const v = scale => (rng() * 2 - 1) * scale, ball = newBall(id, 1 + v(0.5), 0.5 + v(0.3));
    return Object.assign(ball, {vx: v(6), vy: v(6), wx: v(200), wy: v(200), wz: v(200)});
}

function unitLines({style, table, balls, cloth}, seed) {
    const s = createSetup(style, {table, balls, cloth}), rng = random(seed), lines = [`mesa ${style} ${table} ${balls} ${cloth}`];
    for (let i = 0; i < 4; i++) {
        const angle = rng() * Math.PI * 2, nx = Math.cos(angle), ny = Math.sin(angle);
        const a = loose(rng), b = loose(rng, 1), rolling = loose(rng), before = [a, b].flatMap(state);
        // Metade das bolas começa quase rolando, para passar pela troca de deslizamento para rolamento.
        if (i % 2) Object.assign(rolling, {wx: rolling.vy / s.ballRadius * (1 + 1e-4 * rng()), wy: -rolling.vx / s.ballRadius});
        const start = state(rolling);
        for (let n = 0; n < 50; n++) moveBall(rolling, STEP, s);
        lines.push(`anda ${all(start)} ${all(state(rolling))}`);
        hitBalls(a, b, nx, ny, s);
        lines.push(`choque ${all([nx, ny])} ${all(before)} ${all([a, b].flatMap(state))}`);
        const c = loose(rng), entering = state(c);
        hitCushion(c, nx, ny, s);
        lines.push(`tabela ${all([nx, ny])} ${all(entering)} ${all(state(c))}`);
        const power = Math.floor(rng() * 10001), x = Math.floor(rng() * 2001) - 1000, y = Math.floor(rng() * 2001) - 1000;
        lines.push(`forca ${power} ${x} ${y} ${bits(ballSpeed(power / 10000, s, cleanSpin({x: x / 1000, y: y / 1000})))}`);
    }
    return lines;
}

/* ---------- Tacadas inteiras ---------- */

/** Resumo de 32 bits de todas as posições, velocidades e rotações a cada 64 passos. */
function follow(physics) {
    let hash = 0x811c9dc5, steps = 0;
    while (physics.moving && steps < 180000) {
        physics.substep(); steps++;
        if (steps % 64) continue;
        for (const ball of physics.balls) for (const value of state(ball)) {
            view.setFloat64(0, value);
            hash = Math.imul(hash ^ view.getUint32(0), 0x01000193);
            hash = Math.imul(hash ^ view.getUint32(4), 0x01000193);
        }
    }
    return {steps, hash: (hash >>> 0).toString(16).padStart(8, '0')};
}

function shotLines(name, combo, physics, {angle, power, x, y}) {
    const lines = [`tacada ${name} ${combo.style} ${combo.table} ${combo.balls} ${combo.cloth}`];
    for (const b of physics.balls) lines.push(`bola ${b.id} ${all([b.x, b.y])}`);
    physics.strike(angle, power / 10000, {x: x / 1000, y: y / 1000});
    const cue = physics.balls[0];
    lines.push(`sai ${power} ${x} ${y} ${bits(physics.strongest)} ${all(state(cue).slice(2))}`);
    const {steps, hash} = follow(physics), e = physics.events;
    lines.push(`passos ${steps} ${hash}`);
    for (const b of physics.balls) lines.push(`fim ${b.id} ${b.pocketed ? b.pocket : '-'} ${all([b.x, b.y])}`);
    lines.push(`relato ${e.firstHit ?? '-'} ${ids(e.pocketed)} ${e.rails} ${e.railAfterContact ? 1 : 0} ${e.ballHits} ${ids(e.railed)} ${ids(e.crossed)}`);
    return lines;
}

const spin = rng => ({x: Math.floor(rng() * 1401) - 700, y: Math.floor(rng() * 1401) - 700});

function breakLines(combo, seed) {
    const rng = random(seed), {style, table, balls, cloth} = combo, game = new GAMES[style]({setup: {table, balls, cloth}, rng});
    if (game.state.ballInHand) game.returnCue();
    const cue = game.balls[0], first = game.balls[1], fast = style === 'bola8' || style === 'bola9';
    game.breakShot(fast);
    const aim = Math.atan2(first.y - cue.y, first.x - cue.x) + (rng() - 0.5) * 0.02;
    return shotLines('saida', combo, game.physics, {angle: aim, power: fast ? 10000 : 5000 + Math.floor(rng() * 4000), ...spin(rng)});
}

function looseLines(combo, seed) {
    const rng = random(seed), setup = createSetup(combo.style, combo), r = setup.ballRadius, balls = [];
    while (balls.length < 7) {
        const x = r + rng() * (setup.width - 2 * r), y = r + rng() * (setup.height - 2 * r);
        if (balls.every(b => Math.hypot(b.x - x, b.y - y) > 2 * r + 0.001)) balls.push(newBall(balls.length, x, y));
    }
    const target = balls[1 + Math.floor(rng() * 6)], cue = balls[0];
    const aim = Math.atan2(target.y - cue.y, target.x - cue.x) + (rng() - 0.5) * 0.06;
    return shotLines('solta', combo, new BilharFisica(balls, setup), {angle: aim, power: 2500 + Math.floor(rng() * 7501), ...spin(rng)});
}

/* ---------- Linha de mira ---------- */

/** Mira do protótipo: usa funções sem bits garantidos, por isso é conferida com tolerância. */
function aimLines(combo, seed) {
    const rng = random(seed), setup = createSetup(combo.style, combo), r = setup.ballRadius, lines = [];
    const game = new MesaGame(combo.style, {setup}), balls = [];
    while (balls.length < 5) {
        const x = r + rng() * (setup.width - 2 * r), y = r + rng() * (setup.height - 2 * r);
        if (balls.every(b => Math.hypot(b.x - x, b.y - y) > 2 * r + 0.001)) balls.push(newBall(balls.length, x, y));
    }
    game.state = {}; game.rack(balls);
    lines.push(`mesa ${combo.style} ${combo.table} ${combo.balls} ${combo.cloth}`, ...balls.map(b => `bola ${b.id} ${all([b.x, b.y])}`));
    for (let i = 0; i < 6; i++) {
        const turn = Math.floor(rng() * 4294967296), {x, y} = spin(rng), power = 1000 + Math.floor(rng() * 9001);
        const p = game.predict(turn / 4294967296 * Math.PI * 2, {spin: {x: x / 1000, y: y / 1000}, power: power / 10000});
        const end = p.ghost || p.rail, dirs = p.ghost ? [p.objectDir.x, p.objectDir.y, p.cueDir.x, p.cueDir.y, p.cut] : [0, 0, 0, 0, 0];
        lines.push(`mira ${turn} ${power} ${x} ${y} ${p.targetId ?? '-'} ${p.pocket ? 1 : 0} ${p.bounces} ${all([p.distance, end.x, end.y, ...dirs])}`);
    }
    return lines;
}

save('perfis.txt', combos.flatMap(profileLines));
save('contas.txt', combos.flatMap((combo, i) => unitLines(combo, 1000 + i)));
save('tacadas.txt', combos.flatMap((combo, i) => [breakLines(combo, 2000 + i), looseLines(combo, 3000 + i), looseLines(combo, 4000 + i)].flat()));
const aim = join(__dirname, '../../crates/mb-aim/tests/vetores');
mkdirSync(aim, {recursive: true});
writeFileSync(join(aim, 'mira.txt'), [header, ...combos.flatMap((combo, i) => aimLines(combo, 5000 + i)), ''].join('\n'));
console.log(`${combos.length} combinações`);
