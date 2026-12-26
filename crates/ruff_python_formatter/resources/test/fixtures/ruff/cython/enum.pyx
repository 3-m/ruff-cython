cdef enum Colour:  # as the C library spells it
    RED
    GREEN = 2
    BLUE "BLUE_C" = GREEN + 1


# Constants written on one line of an indented body are still one per line.
cdef enum Flavour:
    SWEET, SOUR

    BITTER


cpdef enum Mode:
    """Passed on to the Python enum that `cpdef` generates."""

    READ = 0
    WRITE = 1


ctypedef enum Status:
    OK


cdef enum class State(unsigned int):
    IDLE


cdef enum struct Tag:
    FIRST


# An anonymous enum exists only to introduce its constants.
cdef enum:
    SEEK_SET
    SEEK_CUR


# The one-line form is a different construct and stays on one line.
cdef enum: WAIT_LOCK, NOWAIT_LOCK


cpdef enum DocumentedNothing:  # Header comment without a pass.
    """An enum with only a docstring."""


def following_function():
    pass  # This pass does not belong to the enum.


cdef enum Nothing:
    pass

cdef enum CommentedNothing:  # Header comment for an empty enum.
    # The formatter synthesizes the required pass.
    pass  # Trailing comment for the synthesized pass.

# The blank lines after a synthesized pass's trailing comment are counted once.
cdef int after_commented_nothing = 1


cpdef enum CommentedDocstring:
    """An enum with only a docstring."""  # Trailing comment for the docstring.


cdef enum OneLineNothing: pass  # Trailing comment for the one-line pass.


cdef int after_one_line_nothing = 2
