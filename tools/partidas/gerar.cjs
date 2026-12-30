/* Joga partidas inteiras no protótipo e grava cada passo, para conferir as regras do porte em Rust.
   Uso: node tools/partidas/gerar.cjs <pasta do protótipo> <revisão do protótipo> [arquivo com frases]
   As regras não têm frases. Quem as escreve, como um aplicativo, pode pedir no terceiro argumento um arquivo que as traz.
   Posições arredondadas a 1 µm antes de cada julgamento: o arquivo fica menor e os dois lados partem do mesmo ponto. */
'use strict';
const {writeFileSync} = require('node:fs');
const {join, resolve} = require('node:path');

const [source, revision, spoken] = process.argv.slice(2);
if (!source || !revision) { console.error('uso: node gerar.cjs <pasta do protótipo> <revisão>'); process.exit(1); }
const load = name => require(join(resolve(source), 'js', name));
const {BilharFisica} = load('bilhar-fisica.js');
const {SinucaGame} = load('sinuca-engine.js'), {Bola9Game} = load('bola9-engine.js');
const {SnookerGame} = load('snooker-engine.js'), {SinucaBrasileiraGame} = load('sinuca-brasileira-engine.js');
const MAKE = {eight: o => new SinucaGame({...o, mode: 'eight'}), practice: o => new SinucaGame({...o, mode: 'practice'}),
    nine: o => new Bola9Game({...o, race: 2}), snooker: o => new SnookerGame({...o, race: 2}), brazilian: o => new SinucaBrasileiraGame({...o, race: 2})};

function random(seed) {
    return () => {
        seed = (seed + 0x6d2b79f5) | 0;
        let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}
const micro = v => Math.round(v * 1e6) / 1e6;
const VOLTA = 4294967296;

class Match {
    constructor(kind, table, seed, skill) {
        Object.assign(this, {kind, rng: random(seed), skill, steps: []});
        this.game = MAKE[kind]({rng: this.rng, setup: {table}});
        this.table = this.game.table;
        this.round();
        this.note({do: 'start', game: kind, table, balls: this.positions()}, true);
    }

    round() { for (const b of this.game.balls) { b.x = micro(b.x); b.y = micro(b.y); } }
    positions() { return this.game.balls.map(b => (b.pocketed ? [b.id, b.pocket] : [b.id, b.x, b.y])); }

    note(step, quiet) {
        const {rng, table, ...s} = this.game.state, g = this.game;
        const extra = {score: g.score ?? s.score, frames: g.frames, left: g.pointsLeft && !s.over ? g.pointsLeft() : undefined, targets: g.targets && !s.over && !s.choice ? g.targets() : undefined};
        // Cópia agora: o protótipo altera estas listas nas tacadas seguintes.
        this.steps.push(JSON.parse(JSON.stringify({...step, state: {...s, ...extra}, ...(quiet ? {} : {balls: this.positions()})})));
    }

    place() {
        const {game, rng} = this, {width, height, headX} = this.table;
        for (let i = 0; i < 200; i++) {
            const near = rng() < 0.5 ? headX * 0.8 : rng() * width, p = game.clampHand({x: near, y: rng() * height}), x = micro(p.x), y = micro(p.y);
            if (game.placeCue(x, y)) return this.note({do: 'place', x, y}, true);
        }
        throw new Error('sem lugar para a branca');
    }

    /** Tacadas que mandam uma bola da vez a uma caçapa, com erro que depende da habilidade. */
    ideas() {
        const {game, rng, table} = this, {cue} = game, R = table.ballRadius, wanted = game.targets ? game.targets() : this.poolTargets();
        const live = game.balls.filter(b => b.id && !b.pocketed), pool = wanted ? live.filter(b => wanted.includes(b.id)) : live, list = [];
        for (const b of pool) for (const p of table.pockets) {
            const px = p.x - b.x, py = p.y - b.y, pl = Math.hypot(px, py), gx = b.x - px / pl * 2 * R, gy = b.y - py / pl * 2 * R;
            const dx = gx - cue.x, dy = gy - cue.y, d = Math.hypot(dx, dy), cut = (dx * px + dy * py) / (d * pl);
            if (cut > 0.25) list.push({angle: Math.atan2(dy, dx), rank: cut - 0.15 * pl - 0.1 * d + rng() * 0.2});
        }
        return list.sort((a, b) => b.rank - a.rank).slice(0, 8);
    }

    poolTargets() {
        const {game} = this, s = game.state;
        if (game.mode === 'practice') return [s.next];
        const g = s.groups[s.turn];
        if (!g) return null;
        const left = game.remaining(g);
        return left.length ? left : [8];
    }

    pick() {
        const {game, rng} = this, wild = () => ({turn: Math.floor(rng() * VOLTA), power: 500 + Math.floor(rng() * 9500), x: Math.floor(rng() * 1201) - 600, y: Math.floor(rng() * 1201) - 600});
        const opening = game.shots === 0;
        const ideas = this.ideas().map(({angle}) => ({turn: Math.floor((angle / (2 * Math.PI) + 2) % 1 * VOLTA), power: opening ? 9000 : 3500 + Math.floor(rng() * 3000), x: 0, y: Math.floor(rng() * 801) - 400}));
        if (!ideas.length || rng() > this.skill) return rng() < 0.4 || !ideas.length ? wild() : ideas[Math.floor(rng() * ideas.length)];
        // Joga cada ideia numa cópia e fica com a primeira que derruba uma bola sem perder a branca.
        for (const shot of ideas) {
            const copy = new BilharFisica(game.balls.map(b => ({...b})), this.table);
            copy.strongest = game.physics.strongest;
            copy.strike(shot.turn / VOLTA * Math.PI * 2, shot.power / 10000, {x: shot.x / 1000, y: shot.y / 1000});
            copy.settle();
            const {pocketed, firstHit} = copy.events, wanted = game.targets ? game.targets() : this.poolTargets();
            if (pocketed.length && !pocketed.includes(0) && (!wanted || wanted.includes(firstHit) && pocketed.every(id => wanted.includes(id)))) return shot;
        }
        return ideas[0];
    }

    shoot() {
        const {game} = this, shot = this.pick(), before = game.physics;
        game.shoot(shot.turn / VOLTA * Math.PI * 2, shot.power / 10000, {x: shot.x / 1000, y: shot.y / 1000});
        before.settle();
        this.round();
        const end = this.positions(), {firstHit, pocketed, rails, railAfterContact, railed, crossed} = before.events;
        const outcome = game.finishShot();
        this.note({do: 'shoot', shot, end, events: {firstHit, pocketed, rails, railAfterContact, railed, crossed}, outcome});
    }

    /** Passos que não são tacada: nomear, anunciar push out, equilibrar o placar para forçar desempates, desistir. */
    aside() {
        const {game, rng, kind} = this, s = game.state, live = game.balls.filter(b => b.id && !b.pocketed);
        if (kind === 'nine' && s.canPush && rng() < 0.5) { game.setPushOut(true); this.note({do: 'push'}, true); }
        if (!game.nominate) return;
        if (live.length === 1 && !s.respotted && rng() < 0.7) {
            // Encaçapar a última deixa o placar empatado.
            const id = live[0].id, worth = kind === 'snooker' ? id - 14 : id;
            s.scores[s.turn] = 40; s.scores[1 - s.turn] = 40 + worth;
            this.note({do: 'scores', scores: [...s.scores]}, true);
        }
        const open = live.filter(b => game.canNominate(b.id));
        if (open.length && rng() < 0.3) { const {id} = open[Math.floor(rng() * open.length)]; game.nominate(id); this.note({do: 'nominate', id}, true); }
    }

    next() {
        const {game} = this;
        if (game.nextRack) game.nextRack(); else if (game.nextFrame) game.nextFrame(); else game.reset();
        this.round();
        this.note({do: 'next', balls: this.positions()}, true);
    }

    /** Joga até `limit` tacadas, passando para a partida seguinte quando uma acaba. */
    play(limit) {
        const {game, rng} = this;
        for (let shots = 0; shots < limit; shots++) {
            if (game.state.over) this.next();
            if (game.choices && game.choices()) {
                const {options} = game.choices(), {id} = options[Math.floor(rng() * options.length)];
                game.choose(id);
                this.note({do: 'choose', id});
            }
            if (game.state.ballInHand) this.place();
            if (game.concede && shots > 20 && rng() < 0.01) { game.concede(); this.note({do: 'concede'}, true); continue; }
            this.aside();
            this.shoot();
        }
        return this.steps;
    }
}

const PLAN = [['eight', 'pool9', 0.85, 60], ['eight', 'pool7', 0.4, 40], ['practice', 'pool9', 0.95, 40], ['practice', 'pool8', 0.5, 25],
    ['nine', 'pool9', 0.8, 60], ['nine', 'pool7', 0.3, 60], ['snooker', 'snooker12', 0.9, 110], ['snooker', 'snooker10', 0.97, 110], ['snooker', 'snooker12', 0.3, 60],
    ['brazilian', 'sinuca284', 0.85, 90], ['brazilian', 'sinuca200', 0.95, 90], ['brazilian', 'sinuca284', 0.3, 50]];
const matches = PLAN.map(([kind, table, skill, limit], i) => new Match(kind, table, 700 + i, skill).play(limit));
const write = (path, matches) => writeFileSync(path, `{"origem": "gerado por tools/partidas/gerar.cjs a partir do protótipo ${revision}",\n"partidas": [\n${matches.map(m => `[${m.map(s => JSON.stringify(s)).join(',\n')}]`).join(',\n')}\n]}\n`);
const silent = ({state: {message, ...state}, ...step}) => ({...step, state});
write(join(__dirname, '../../crates/mb-rules/tests/vetores/partidas.json'), matches.map(match => match.map(silent)));
if (spoken) write(resolve(spoken), matches);

const steps = matches.flat(), count = test => steps.filter(test).length;
console.log({passos: steps.length, tacadas: count(s => s.do === 'shoot'), faltas: count(s => s.outcome?.foul), miss: count(s => s.outcome?.miss), livre: count(s => s.outcome?.freeBall),
    fins: count(s => s.do === 'shoot' && s.state.over), empates: count(s => s.outcome?.respotted), escolhas: count(s => s.do === 'choose'), push: count(s => s.do === 'push'),
    castigos: count(s => s.outcome?.castigo), repetidas: count(s => s.outcome?.replay), desistencias: count(s => s.do === 'concede')});
