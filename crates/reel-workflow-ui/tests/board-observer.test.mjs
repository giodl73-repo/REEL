import assert from "node:assert/strict";
import test from "node:test";
import {createRefreshQueue,observationChange} from "../src/board-observer.mjs";
const deferred=()=>{let resolve,reject;const promise=new Promise((yes,no)=>{resolve=yes;reject=no;});return {promise,resolve,reject};};

test("polls join an in-flight read; manual bursts schedule one trailing read",async()=>{
  const first=deferred(),started=deferred(),second=deferred(),nextStarted=deferred();
  const calls=[];let active=0,maximum=0;
  const refresh=createRefreshQueue(async force=>{
    active++;maximum=Math.max(maximum,active);calls.push(force);
    if(calls.length===1){started.resolve();await first.promise;}else{nextStarted.resolve();await second.promise;}
    active--;
  });
  const run=refresh();await started.promise;
  for(let i=0;i<20;i++)assert.equal(refresh(),run);
  for(let i=0;i<20;i++)assert.equal(refresh(true),run);
  assert.deepEqual(calls,[false]);first.resolve();await nextStarted.promise;
  for(let i=0;i<20;i++)assert.equal(refresh(),run);
  second.resolve();await run;assert.deepEqual(calls,[false,true]);assert.equal(maximum,1);
});

test("a manual click before a queued read starts promotes that single read",async()=>{
  const calls=[],refresh=createRefreshQueue(async force=>calls.push(force));
  const run=refresh();assert.equal(refresh(true),run);assert.equal(refresh(true),run);
  await run;assert.deepEqual(calls,[true]);
});

test("a poll during an in-flight read does not cause trailing traffic",async()=>{
  const gate=deferred(),started=deferred();let count=0;
  const refresh=createRefreshQueue(async()=>{count++;started.resolve();await gate.promise;});
  const run=refresh();await started.promise;refresh();refresh();gate.resolve();await run;assert.equal(count,1);
});

test("queue unlocks after rejection so an explicit retry can succeed",async()=>{
  let count=0;
  const refresh=createRefreshQueue(async()=>{if(++count===1)throw new Error("Synthetic unavailable observation");return count;});
  await assert.rejects(refresh(),/unavailable/);await refresh(true);assert.equal(count,2);
});

test("a manual click during a trailing read requests a later read without overlap",async()=>{
  const gates=[deferred(),deferred()],starts=[deferred(),deferred()];let count=0;
  const refresh=createRefreshQueue(async()=>{const index=count++;if(index<2){starts[index].resolve();await gates[index].promise;}});
  const run=refresh();await starts[0].promise;refresh(true);gates[0].resolve();await starts[1].promise;
  refresh(true);gates[1].resolve();await run;assert.equal(count,3);
});

test("observation acceptance preserves pins, revision ordering and content identity",()=>{
  const current=Object.freeze({board_pin:"pin-a",revision:8,basis_sha256:"basis-a"});
  assert.equal(observationChange(null,current),"changed");
  assert.equal(observationChange(current,{...current,revision:7,basis_sha256:"old"}),"stale");
  assert.equal(observationChange(current,{...current,revision:9}),"unchanged");
  assert.equal(observationChange(current,{...current,revision:9,basis_sha256:"basis-b"}),"changed");
  assert.throws(()=>observationChange(current,{...current,board_pin:"pin-b",revision:1}),/Source changed/);
});
