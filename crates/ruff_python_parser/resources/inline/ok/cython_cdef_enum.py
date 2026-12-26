# parse_options: {"mode": "cython"}
cdef enum Color:
    RED
    GREEN = 2
    BLUE "BLUE_C" = 3
cdef enum: ANON_A, ANON_B
cdef enum Trailing: A, B,
cpdef enum class Flavour(unsigned int):
    """Exposed to Python as an IntEnum."""
    SWEET = 1
    SOUR = 2
cdef enum struct ParrotState:
    RESTING
cdef enum class Renamed "sorted":
    ASCENDING
ctypedef public api enum Exported: EXPORTED_A
cdef enum WithPass:
    pass
