import assert from "node:assert/strict";

export const hostStages=["wait","guards","journal","binding","inputs","projection","encode","commit"];

// Parse only this host's fixed, identifier-free Server-Timing representation.
export function parseHostTiming(header) {
  assert.equal(typeof header,"string","The Windows benchmark host must enable --timings.");
  const metrics=new Map();
  for(const metric of header.split(/,\s*/)){
    const name=metric.split(";",1)[0];assert.ok(!metrics.has(name),`Duplicate metric ${name}`);metrics.set(name,metric);
  }
  assert.equal(metrics.size,hostStages.length+5);
  const observation=/^observation;dur=([\d.]+);desc="(fixed|throttled|reused|projected)"$/.exec(metrics.get("observation"));
  assert.ok(observation,"Missing/invalid observation metric.");
  const number=value=>{const parsed=Number(value);assert.ok(Number.isFinite(parsed)&&parsed>=0);return parsed;};
  const integer=value=>{const parsed=number(value);assert.ok(Number.isSafeInteger(parsed));return parsed;};
  const stages=Object.fromEntries(hostStages.map(name=>{
    const match=new RegExp(`^${name};dur=([\\d.]+);desc="calls=(\\d+)"$`).exec(metrics.get(name));assert.ok(match,`Missing/invalid stage ${name}`);
    return [name,{ms:number(match[1]),calls:integer(match[2])}];
  }));
  const counter=name=>{const match=new RegExp(`^${name};desc="(\\d+)"$`).exec(metrics.get(name));assert.ok(match);return integer(match[1]);};
  return {outcome:observation[2],ms:number(observation[1]),stages,watches:counter("watches"),record_bytes:counter("record_bytes"),journal_reuses:counter("journal_reuses"),projection_reuses:counter("projection_reuses")};
}

export function assertHostBudget(timing,{watches,outcome,refused=0,replays,projectionReuses}) {
  if(outcome)assert.equal(timing.outcome,outcome);
  assert.equal(timing.stages.wait.calls,1);
  const observed=["reused","projected"].includes(timing.outcome),projected=timing.outcome==="projected";
  assert.equal(timing.watches,observed?watches:0);
  assert.equal(timing.stages.guards.calls,timing.watches,"Every eligible refresh must guard all declared watches.");
  const replayed=timing.stages.journal.calls;
  assert.equal(replayed+timing.journal_reuses,observed?watches-refused:0,"Each eligible journal must either replay or reuse a successfully bound leased snapshot.");
  assert.equal(timing.stages.binding.calls,replayed,"Fresh replay must still bind its exact ticket.");
  if(replays!==undefined)assert.equal(replayed,replays);
  assert.equal(timing.stages.inputs.calls,observed?1:0);
  for(const stage of ["projection","encode","commit"])assert.equal(timing.stages[stage].calls,projected?1:0,`${timing.outcome} ${stage} budget`);
  assert.ok(timing.projection_reuses<=(projected?1:0),"Only a changed projection can reuse its encoded public fields.");
  if(projectionReuses!==undefined)assert.equal(timing.projection_reuses,projectionReuses);
  if(!observed)assert.equal(timing.record_bytes,0);
  // Durations are rounded to microseconds for headers; stages are disjoint.
  assert.ok(Object.values(timing.stages).reduce((sum,stage)=>sum+stage.ms,0)<=timing.ms+0.02);
}

export function summarizeHostTimings(samples,summary) {
  return Object.fromEntries([...new Set(samples.map(sample=>sample.outcome))].map(outcome=>{
    const group=samples.filter(sample=>sample.outcome===outcome);
    return [outcome,{samples:group.length,observation_ms:summary(group.map(sample=>sample.ms)),
      stages:Object.fromEntries(hostStages.map(stage=>[stage,{ms:summary(group.map(sample=>sample.stages[stage].ms)),calls:summary(group.map(sample=>sample.stages[stage].calls))}])),
      watches:summary(group.map(sample=>sample.watches)),record_bytes:summary(group.map(sample=>sample.record_bytes)),journal_reuses:summary(group.map(sample=>sample.journal_reuses)),projection_reuses:summary(group.map(sample=>sample.projection_reuses))}];
  }));
}
