"""Given the remaining scalar transcript, both Python interfaces agree."""

from test_hubble import test_transcript_equals_ctypes as replay


def test_remaining_transcript() -> None:
    """Given the other functions and model values, then bits and typed errors agree."""
    replay(remaining=True)
