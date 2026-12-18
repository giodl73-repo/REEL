import test from "node:test";
import assert from "node:assert/strict";
import {hostStages,parseHostTiming,assertHostBudget} from "./browser/host-timings.mjs";

function header(outcome,counts,watches=0,reuses=0,projectionReuses=0){
  return [`observation;dur=12.000;desc="${outcome}"`,...hostStages.map(stage=>`${stage};dur=0.100;desc="calls=${counts[stage]||0}"`),`watches;desc="${watches}"`,`record_bytes;desc="${watches*100}"`,`journal_reuses;desc="${reuses}"`,`projection_reuses;desc="${projectionReuses}"`].join(", ");
}
test("host budgets distinguish guarded reuse, changed projection and skipped observations",()=>{
  const reused={wait:1,guards:32,journal:32,binding:32,inputs:1};
  assertHostBudget(parseHostTiming(header("reused",reused,32)),{watches:32,outcome:"reused"});
  assertHostBudget(parseHostTiming(header("projected",{...reused,projection:1,encode:1,commit:1},32)),{watches:32,outcome:"projected"});
  for(const outcome of ["fixed","throttled"])assertHostBudget(parseHostTiming(header(outcome,{wait:1})),{watches:outcome==="fixed"?0:32,outcome});
  assert.throws(()=>assertHostBudget(parseHostTiming(header("reused",{...reused,encode:1},32)),{watches:32}));
  assert.throws(()=>assertHostBudget(parseHostTiming(header("reused",{...reused,journal:0},32)),{watches:32}));
  const cached={wait:1,guards:32,inputs:1};
  assertHostBudget(parseHostTiming(header("reused",cached,32,32)),{watches:32,outcome:"reused",replays:0});
  assert.throws(()=>assertHostBudget(parseHostTiming(header("reused",cached,32,31)),{watches:32}));
  assert.throws(()=>assertHostBudget(parseHostTiming(header("reused",{...cached,binding:1},32,32)),{watches:32}));
  assertHostBudget(parseHostTiming(header("projected",{...cached,projection:1,encode:1,commit:1},32,32,1)),{watches:32,projectionReuses:1});
  assert.throws(()=>assertHostBudget(parseHostTiming(header("reused",cached,32,32,1)),{watches:32}));
  assert.throws(()=>assertHostBudget(parseHostTiming(header("projected",{...cached,projection:1,encode:1,commit:1},32,32,2)),{watches:32}));
});
test("host budgets attribute guard refusal without skipping other watches",()=>{
  const counts={wait:1,guards:32,journal:31,binding:31,inputs:1,projection:1,encode:1,commit:1};
  assertHostBudget(parseHostTiming(header("projected",counts,32)),{watches:32,refused:1});
  assert.throws(()=>assertHostBudget(parseHostTiming(header("projected",{...counts,guards:31},32)),{watches:32,refused:1}));
  assertHostBudget(parseHostTiming(header("projected",{...counts,journal:0,binding:0},32,31)),{watches:32,refused:1,replays:0});
});
test("host metrics reject absent, duplicate, malformed and nonfinite fields",()=>{
  const valid=header("fixed",{wait:1});
  for(const value of [null,"",valid+", wait;dur=0;desc=\"calls=0\"",valid.replace("12.000","NaN"),valid.replace("12.000","1..2"),valid.replace("calls=1","calls=-1"),valid.replace("record_bytes","unexpected")])assert.throws(()=>parseHostTiming(value));
});
