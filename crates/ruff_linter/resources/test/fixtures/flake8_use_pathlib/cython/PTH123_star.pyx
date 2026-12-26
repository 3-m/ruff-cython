# A Cython wildcard import may define `open`, so this must not be treated as
# the Python builtin.
# not-applicable(cdef): wildcard imports make builtin lookup uncertain
# not-applicable(cpdef): wildcard imports make builtin lookup uncertain
# not-applicable(cdef class): wildcard imports make builtin lookup uncertain
from posix.fcntl cimport *

open("file.txt")  # no PTH123

# Explicit cimports continue to shadow builtins.
from posix.fcntl cimport open
open("file.txt")  # no PTH123
