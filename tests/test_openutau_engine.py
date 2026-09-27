"""The engine adapter rejects malformed or unbound work before synthesis."""

import unittest

from perform.openutau_engine import validate_job
from perform.session import SessionError


class OpenUtauEngineTest(unittest.TestCase):
    def test_job_requires_exact_singer_and_cached_inputs(self):
        job = {"schema": "perform.openutau-job.v1", "job_id": "fixture-1",
               "selection_state": "technical-audition-only", "language": "es",
               "singer_id": "fixture", "singer_model_id": "fixture-singer",
               "vocoder_model_id": "fixture-vocoder", "singer_bundle_sha256": "c" * 64,
               "vocoder_bundle_sha256": "d" * 64,
               "ustx": {"logical_id": "fixture-ustx", "bytes": 10, "sha256": "a" * 64,
                        "cache_uri": "cache://sha256/" + "a" * 64},
               "runtime_core": {"logical_id": "fixture-core", "bytes": 20, "sha256": "b" * 64,
                                "cache_uri": "cache://sha256/" + "b" * 64}}
        validate_job(job)
        with self.assertRaises(SessionError):
            validate_job(dict(job, singer_id=""))
        with self.assertRaises(SessionError):
            validate_job(dict(job, singer_id="../different-model"))
        with self.assertRaises(SessionError):
            validate_job(dict(job, runtime_core=dict(job["runtime_core"], cache_uri="file:///tmp/core")))
        with self.assertRaises(SessionError):
            validate_job(dict(job, selection_state="selected"))
        with self.assertRaises(SessionError):
            validate_job(dict(job, voice_color=""))
        validate_job(dict(job, voice_color="05 Soil"))


if __name__ == "__main__":
    unittest.main()
