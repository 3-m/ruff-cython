import cython


cdef int local_c_numeric(int other):
    cdef int value = 1
    if value < other:  # PLR1730
        value = other
    return value


cdef int* local_c_pointer(int* other):
    cdef int* value = NULL
    if value < other:  # PLR1730
        value = other
    return value


cdef int pointer_element(int* values, int other):
    if values[0] < other:  # PLR1730
        values[0] = other
    return values[0]


cdef int typed_c_parameters(int left, int right):
    if left < right:  # PLR1730
        left = right
    return left


cpdef int min_cpdef(int left, int right):
    if left < right:  # PLR1730
        left = right
    return left


def python_objects(object left, object right):
    if left < right:  # PLR1730
        left = right
    return left


cdef class Container:
    cdef int value

    def update(self, int other):
        if self.value < other:  # PLR1730
            self.value = other

    cpdef int get_max(self, int other):
        if self.value < other:  # PLR1730
            self.value = other
        return self.value

# Cdef inside cdef class method
cdef class MinMaxHelper:
    def find_min(self, int a, int b):
        if a < b:
            return a
        return b

# Cpdef for min/max
cdef cdef_min_max(int x, int y):
    if x < y:  # not marked - already has cpdef case above
        return x
    return y

# Cpdef min/max function
cpdef int cdef_class_min(Container obj, int val):
    if val < 100:  # not marked - checking different context
        return val
    return 100


@cython.locals(value=cython.int)
def cython_locals_c_value(other):
    value = 1
    if value < other:
        value = other


@cython.locals(value=cython.object)
def cython_locals_python_object(other):
    value = 1
    if value < other:  # PLR1730
        value = other
