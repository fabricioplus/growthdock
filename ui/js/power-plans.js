// Windows conserva el GUID al renombrar un plan y asigna otro al duplicarlo.
const windowsPlans = new Map([
  ["a1841308-3541-4fab-bc81-f71556f20b4a", {level: "saver", fill: 30}],
  ["381b4222-f694-41f0-9685-ff5bb260df2e", {level: "balanced", fill: 60}],
  ["8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", {level: "performance", fill: 100}],
  ["e9a42b02-d5df-448d-aa00-03f14749eb61", {level: "performance", fill: 100}],
]);
const palette = ["#f472b6", "#2dd4bf", "#b18aff", "#38d6fa", "#e879f9", "#60a5fa"];

export function describePowerPlans(plans) {
  const ids = plans.map(plan => plan.guid.toLowerCase());
  const colors = new Map();
  const used = new Set();
  // Resolver coincidencias en un orden estable aunque Windows cambie el orden del listado.
  for (const id of ids.filter(id => !windowsPlans.has(id)).sort()) {
    const preferred = palette[parseInt(id.slice(0, 8), 16) % palette.length];
    const color = preferred && !used.has(preferred) ? preferred
      : palette.find(candidate => !used.has(candidate)) ?? `hsl(${170 + (colors.size * 67) % 170} 78% 68%)`;
    colors.set(id, color);
    used.add(color);
  }
  return plans.map((plan, index) => {
    const preset = windowsPlans.get(ids[index]);
    if (preset) return {...plan, ...preset, label: `${plan.name} (${preset.fill}%)`};
    // Un perfil personalizado no informa de un porcentaje de rendimiento.
    return {...plan, label: plan.name, level: "custom", color: colors.get(ids[index]), fill: 100};
  });
}
