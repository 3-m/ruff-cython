# Python baseline
def python_baseline(flag=True):  # FBT002
    pass


def python_false(flag=False):  # FBT002
    pass


# Cython: C-typed parameters with a boolean default
def bint_default(bint flag=True):  # FBT002
    pass


def int_with_boolean_default(int flag=False):  # FBT002
    pass


def mixed(int count=1, bint flag=True):  # FBT002
    pass


# Negative cases: keyword-only parameters
def keyword_only(*, bint flag=True):
    pass


def keyword_only_untyped(*, flag=False):
    pass


# Negative cases: other defaults
def other_defaults(int count=1, flag=None, name="x", bint ready=0):
    pass


# Cython: the parameters of `cdef` and `cpdef` functions are positional too
cdef int cdef_default(bint flag=True):  # FBT002
    return flag


cdef int cdef_untyped(flag=False):  # FBT002
    return 0


cpdef int cpdef_default(int count=1, bint flag=True):  # FBT002
    return flag


# Negative cases: other defaults of C functions
cdef int cdef_other_defaults(int count=1, flag=None, name="x", bint ready=0):
    return count


cdef class Switch:
    cdef bint state

    # Cython: `def` methods of an extension type
    def set_state(self, bint flag=True):  # FBT002
        self.state = flag

    def untyped(self, flag=False):  # FBT002
        self.state = flag

    cdef void cdef_method(self, bint flag=True):  # FBT002
        self.state = flag

    cpdef void cpdef_method(self, bint flag=True):  # FBT002
        self.state = flag

    # Negative cases
    def keyword_only(self, *, bint flag=True):
        self.state = flag

    def __post_init__(self, bint other=True):
        self.state = other


# Negative cases: a `cdef` or `cpdef` method of a derived extension type may override an
# inherited vtable entry, so it keeps the base signature
cdef class Derived(Switch):
    cdef void cdef_method(self, bint flag=True):
        self.state = flag

    cpdef void cpdef_method(self, bint flag=True):
        self.state = flag
