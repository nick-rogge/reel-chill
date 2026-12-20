// Settings that only affect this browser. Game rules (fish, prices, odds) live
// on the server in server/game.json, so players can't change them.
export const settings = {
  tracks: ['/assets/theme.mp3', '/assets/track2.mp3', '/assets/track3.mp3'],
  musicGapSeconds: 30, // quiet time between songs
  musicVolume: 0.4,
  effectsVolume: 0.35, // casting and reeling sounds, 0 to 1
  crewCastVolume: 0.6, // other people's casts compared with yours
};
