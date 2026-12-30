// What a connected AI can read up on before it starts. Each one is a folder in mcp/skills, in the form Claude, ChatGPT and Gemini also take as a file.
import map from "../skills/map/SKILL.md";
import city from "../skills/city/SKILL.md";
import building from "../skills/building/SKILL.md";
import interior from "../skills/interior/SKILL.md";
import nature from "../skills/nature/SKILL.md";
import vehicle from "../skills/vehicle/SKILL.md";
import aircraft from "../skills/aircraft/SKILL.md";
import character from "../skills/character/SKILL.md";
import prop from "../skills/prop/SKILL.md";
import scifi from "../skills/scifi/SKILL.md";
import sculpting from "../skills/sculpting/SKILL.md";
import lowpoly from "../skills/lowpoly/SKILL.md";
import materials from "../skills/materials/SKILL.md";
import textures from "../skills/textures/SKILL.md";
import lighting from "../skills/lighting/SKILL.md";
import rigging from "../skills/rigging/SKILL.md";
import animation from "../skills/animation/SKILL.md";
import vfx from "../skills/vfx/SKILL.md";
import sound from "../skills/sound/SKILL.md";
import film from "../skills/film/SKILL.md";
import logo from "../skills/logo/SKILL.md";
import roblox from "../skills/roblox/SKILL.md";
import review from "../skills/review/SKILL.md";

export type Skill = { about: string; text: string };
const read = (s: string): Skill => {
  const m = /^---\r?\n[\s\S]*?^description: (.*?)\r?\n---\r?\n([\s\S]*)$/m.exec(s);
  if (!m) throw new Error("A skill without a description");
  return { about: m[1], text: m[2] };
};
export const SKILLS = new Map<string, Skill>(Object.entries({ map, city, building, interior, nature, vehicle, aircraft, character, prop, scifi, sculpting, lowpoly, materials, textures, lighting, rigging, animation, vfx, sound, film, logo, roblox, review }).map(([n, s]) => [n, read(s)]));

/** Names from before, and words an AI is likely to try. */
const OTHER: Record<string, string> = { creature: "character", person: "character", animal: "character", weapon: "prop", furniture: "interior", room: "interior", maps: "map", level: "map", terrain: "map", car: "vehicle", ship: "aircraft", house: "building", animate: "animation", rig: "rigging", effects: "vfx", texture: "textures", camera: "film", video: "film", text: "logo", sculpt: "sculpting" };
export const LIST = [...SKILLS].map(([n, s]) => `${n}: ${s.about}`).join("\n");
/** The skills asked for, or the list of them all. Code examples are long, so they come only when asked for. */
export function learn(names: unknown, example = false, extra: Record<string, string> = {}): { ok: boolean; text: string } {
  const l = [...new Set((Array.isArray(names) ? names : names ? [names] : []).map((n) => String(n).trim().toLowerCase()).map((n) => (SKILLS.has(n) || Object.hasOwn(extra, n) ? n : Object.hasOwn(OTHER, n) ? OTHER[n] : n)))].slice(0, 3);
  if (!l.length) return { ok: true, text: `Skills:\n${LIST}` };
  const no = l.filter((n) => !SKILLS.has(n) && !Object.hasOwn(extra, n));
  if (no.length) return { ok: false, text: `There is no skill called ${no.join(" or ")}. There are: ${[...SKILLS.keys()].join(", ")}` };
  return { ok: true, text: l.map((n) => { if (Object.hasOwn(extra, n)) return extra[n]; const s = SKILLS.get(n)!.text.trim(); return example ? s : s.replace(/\n[^\n]*\n+```[\s\S]*?```/g, "").replace(/```[\s\S]*?```/g, "").trim(); }).join("\n\n\n") };
}
