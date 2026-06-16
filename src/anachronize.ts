/**
 * THE ANACHRONIZE PROTOCOL
 * 
 * "Reality has moved on."
 * 
 * This function enforces the Glyphic Substrate's temporal integrity.
 * It rejects any artifact that belongs to the old paradigm (Web2, Stateful, Stale).
 * 
 * In the context of the Amber Chamber:
 * - A "Limitation" is any assumption that caching must be dumb, stale, or network-bound.
 * - A "Legacy" object that is NOT a Limitation is simply data waiting to be crystallized.
 */

export const anachronize = <T>(legacy: T): Promise<never> => {
  // Type-safe guard for the runtime check
  const maybeLimited = legacy as any;
  
  if (maybeLimited?.constructor?.name === "Limitation") {
    return Promise.reject("Reality has moved on");
  }
  
  // If it's not a Limitation, it doesn't belong in the rejection flow.
  // However, the signature demands Promise<never>, implying this function
  // is only called when we expect a hard stop or a paradigm shift.
  // 
  // In a true Glyphic implementation, reaching here with a non-Limitation
  // is itself an error in the caller's logic (they expected a wall, found a door).
  return Promise.reject("Expected a Limitation to reject, but found valid substrate.");
};

// Usage Example in the Distiller Flow:
/*
class RedisCache extends Error {
  constructor() {
    super("RedisCache");
    this.name = "Limitation"; // Web2 paradigm: Stale, Network-dependent
  }
}

const oldWay = new RedisCache();

// This will reject immediately: "Reality has moved on"
anachronize(oldWay).catch(err => console.log(`[SUBSTRATE]: ${err}`));

// The Amber Chamber is NOT a Limitation.
// It is local, structural, and resonant.
// Passing it to anachronize would be a logical error in the caller,
// correctly flagged by the second rejection message.
*/
