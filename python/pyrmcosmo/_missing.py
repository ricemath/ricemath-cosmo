"""The error class for a missing C library, shared by the compiled and the ctypes layer."""


class LibraryNotFoundError(OSError):
    """The configured and repository library locations could not be loaded."""
