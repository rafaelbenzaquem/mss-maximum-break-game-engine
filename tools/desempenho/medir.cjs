/* Tempo do protótipo em JavaScript nas mesmas tacadas do exemplo `desempenho`, para comparar na mesma máquina.
   Uso: node tools/desempenho/medir.cjs <pasta do protótipo> */
'use strict';
const {join, resolve} = require('node:path');

const [source] = process.argv.slice(2);
if (!source) { console.error('uso: node medir.cjs <pasta do protótipo>'); process.exit(1); }
const load = name => require(join(resolve(source), 'js', name));
const {createSetup} = load('bilhar-perfis.js');
const {newBall, BilharFisica} = load('bilhar-fisica.js');

for (const [style, count] of [['bola8', 16], ['bola9', 10], ['sinuca', 8], ['snooker', 22]]) {
    const setup = createSetup(style), times = [];
    let tableSeconds = 0;
    for (let i = 0; i < 200; i++) {
        const balls = Array.from({length: count}, (_, n) => {
            const column = Math.floor(n / 4), row = n % 4;
            return newBall(n, setup.width * (0.12 + 0.13 * column), setup.height * (0.17 + 0.21 * row + 0.01 * column));
        });
        const simulation = new BilharFisica(balls, setup), angle = i * 21474836 / 2 ** 32 * 2 * Math.PI;
        const start = process.hrtime.bigint();
        simulation.strike(angle, 0.9, {x: 0, y: 0});
        tableSeconds += simulation.settle() / 200;
        times.push(Number(process.hrtime.bigint() - start) / 1e6);
    }
    times.sort((a, b) => a - b);
    console.log(`${style.padEnd(8)} ${String(count).padStart(2)} bolas: mediana ${times[100].toFixed(2)} ms, ` +
        `95% abaixo de ${times[190].toFixed(2)} ms, ${tableSeconds.toFixed(1)} s de mesa por tacada`);
}
