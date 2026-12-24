// Draws the charts of the introduction from bench.csv with Apache ECharts:
//   npm install --no-save echarts && node docs/intro/charts/make.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import * as echarts from 'echarts';

const here = (name) => new URL(name, import.meta.url);
const rows = readFileSync(here('bench.csv'), 'utf8').trim().split('\n').slice(1).map((line) => {
  const [engine, players, round, seconds] = line.split(',');
  return { engine, players: +players, round: +round, seconds: +seconds };
});
const of = (engine, players) => rows.filter((r) => r.engine === engine && r.players === players).map((r) => r.seconds);
const slowest = (engine, players) => Math.max(...of(engine, players));

const OURS = 'Ason-Chess-Engine', THEIRS = 'bbpPairings';
const themes = {
  light: { surface: '#ffffff', ink: '#191919', soft: '#666666', grid: '#e7e7e7', axis: '#c2c2c2', ours: '#257de0', theirs: '#8f8f8f' },
  dark: { surface: '#191919', ink: '#efefef', soft: '#9c9c9c', grid: '#303030', axis: '#474747', ours: '#338ced', theirs: '#8a8a8a' },
};
const font = "Inter, system-ui, -apple-system, 'Segoe UI', sans-serif";

const common = (t) => ({ animation: false, backgroundColor: t.surface, textStyle: { fontFamily: font, fontSize: 17, color: t.soft } });
const axis = (t, more) => ({
  axisLine: { show: false }, axisTick: { show: false }, splitLine: { show: false },
  axisLabel: { color: t.soft, fontSize: 17, margin: 14 }, ...more,
});

/** Seconds per round with 1000 players. */
function rounds(t) {
  const [ours, theirs] = [of('rust', 1000), of('bbp', 1000)];
  const line = (name, data, color, front) => {
    const peak = data.indexOf(Math.max(...data));
    return {
      name, type: 'line', data, z: front ? 4 : 3, symbol: 'circle', symbolSize: 11, showSymbol: true,
      lineStyle: { width: front ? 4 : 2.5, color, cap: 'round', join: 'round' },
      itemStyle: { color, borderColor: t.surface, borderWidth: 2 },
      areaStyle: { color, opacity: front ? 0.16 : 0.08 },
      label: {
        show: true, position: 'top', distance: 10, color: t.ink, fontSize: 24, fontWeight: 700,
        formatter: (p) => (p.dataIndex === peak ? `${p.value.toFixed(1)} s` : ''),
      },
    };
  };
  return {
    ...common(t),
    legend: { left: 24, top: 18, itemGap: 28, itemWidth: 22, itemHeight: 11, textStyle: { color: t.ink, fontSize: 18, fontWeight: 600 }, data: [OURS, THEIRS] },
    grid: { left: 70, right: 30, top: 84, bottom: 46 },
    xAxis: axis(t, { type: 'category', boundaryGap: false, data: ours.map((_, i) => String(i + 1)), axisLine: { show: true, lineStyle: { color: t.axis } } }),
    yAxis: axis(t, {
      type: 'value', max: 60, interval: 20, splitLine: { show: true, lineStyle: { color: t.grid } },
      axisLabel: { color: t.soft, fontSize: 17, formatter: '{value} s' },
    }),
    series: [line(OURS, ours, t.ours, true), line(THEIRS, theirs, t.theirs, false)],
  };
}

/** How many times faster the slowest round is, by number of players. */
function speedup(t) {
  const sizes = [...new Set(rows.map((r) => r.players))];
  const times = sizes.map((n) => slowest('bbp', n) / slowest('rust', n));
  return {
    ...common(t),
    grid: { left: 30, right: 150, top: 56, bottom: 46 },
    xAxis: axis(t, { type: 'category', data: sizes.map(String), axisLine: { show: true, lineStyle: { color: t.axis } } }),
    yAxis: axis(t, { type: 'value', min: 0, max: 9, axisLabel: { show: false } }),
    series: [{
      type: 'bar', data: times, barWidth: 44,
      itemStyle: { color: t.ours, borderRadius: [6, 6, 0, 0] },
      label: { show: true, position: 'top', distance: 10, color: t.ink, fontSize: 24, fontWeight: 700, formatter: (p) => `${p.value.toFixed(1)}×` },
      markLine: {
        silent: true, symbol: 'none', data: [{ yAxis: 1 }],
        lineStyle: { color: t.soft, type: [6, 4], width: 1.5 },
        label: { position: 'end', color: t.soft, fontSize: 16, formatter: `${THEIRS}\n1×`, align: 'left', lineHeight: 21 },
      },
    }],
  };
}

for (const [mode, t] of Object.entries(themes)) {
  for (const [name, option] of Object.entries({ rounds: rounds(t), speedup: speedup(t) })) {
    const chart = echarts.init(null, null, { renderer: 'svg', ssr: true, width: 840, height: 400 });
    chart.setOption(option);
    writeFileSync(here(`${name}-${mode}.svg`), chart.renderToSVGString() + '\n');
    chart.dispose();
  }
}
