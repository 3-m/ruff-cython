from typing import Optional, Union

# Python baseline
def python_baseline(flag: bool):  # FBT001
    pass


def python_optional(flag: Optional[bool] = None):  # FBT001
    pass


def python_union(flag: Union[bool, int]):  # FBT001
    pass


# Cython: the C boolean type `bint` is a boolean-typed parameter too
def bint_parameter(bint flag):  # FBT001
    pass


def bint_with_default(int count, bint flag=True):  # FBT001
    pass


# Cython: a `const` or `volatile` qualifier doesn't change the C boolean type
def const_bint(const bint flag):  # FBT001
    pass


def volatile_bint(volatile bint flag):  # FBT001
    pass


# Cython: only the `bint` parameter is reported
def mixed(int count, double ratio, bint flag):  # FBT001
    pass


# Negative cases: keyword-only parameters
def keyword_only_annotation(*, flag: bool):
    pass


def keyword_only_bint(*, bint flag):
    pass


# Negative cases: parameters that aren't booleans
def numeric(int count, double ratio, flag: int):
    pass


def object_typed(object flag, list items):
    pass


# Negative case: a property setter takes a single value
class Python:
    @property
    def value(self):
        return 1

    @value.setter
    def value(self, bint value):
        pass


# Cython: the parameters of `cdef` and `cpdef` functions are positional too. A bare `bool`
# annotation is the C type `bint`.
cdef int cdef_bint(bint flag):  # FBT001
    return flag


cdef int cdef_annotation(flag: bool):  # FBT001
    return flag


cpdef int cpdef_bint(int count, bint flag):  # FBT001
    return flag


cpdef int cpdef_annotation(flag: bool = True):  # FBT001
    return flag


cdef int cdef_const_bint(const bint flag):  # FBT001
    return flag


cpdef int cpdef_const_bint(const bint flag):  # FBT001
    return flag


# Negative cases: parameters of C functions that aren't booleans
cdef int cdef_const_bint_pointer(const bint *flag):
    return 0


cdef int cdef_const_bint_array(const bint flags[4]):
    return 0


cdef int cdef_numeric(int count, double ratio, flag: int):
    return count


cdef int cdef_object(object flag, list items):
    return 0


cdef class Switch:
    cdef bint state

    # Cython: `def` methods of an extension type
    def set_state(self, bint flag):  # FBT001
        self.state = flag

    def annotated(self, flag: bool):  # FBT001
        self.state = flag

    cdef void cdef_method(self, bint flag):  # FBT001
        self.state = flag

    cpdef void cpdef_method(self, bint flag):  # FBT001
        self.state = flag

    cdef void cdef_const_method(self, const bint flag):  # FBT001
        self.state = flag

    # Negative cases
    def keyword_only(self, *, bint flag):
        self.state = flag

    def __eq__(self, bint other):
        return self.state == other


# Negative cases: a `cdef` or `cpdef` method of a derived extension type may override an
# inherited vtable entry, so it keeps the base signature
cdef class Derived(Switch):
    cdef void cdef_method(self, bint flag):
        self.state = flag

    cpdef void cpdef_method(self, bint flag):
        self.state = flag
