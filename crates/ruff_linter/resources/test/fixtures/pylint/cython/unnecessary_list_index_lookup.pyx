cdef c_function(list letters):
    for index, letter in enumerate(letters):
        print(letters[index])  # PLR1736


cpdef cpdef_function(list letters):
    for index, letter in enumerate(letters):
        print(letters[index])  # PLR1736


cdef c_typed_index(list letters):
    cdef Py_ssize_t index
    cdef object letter
    for index, letter in enumerate(letters):
        print(letters[index])  # PLR1736


cdef memoryview_sequence(double[:] values):
    for index, value in enumerate(values):
        print(values[index])  # PLR1736


cdef comprehension(list letters):
    return [letters[index] for index, letter in enumerate(letters)]  # PLR1736


cdef class Container:
    cdef list letters

    def report(self):
        for index, letter in enumerate(self.letters):
            print(letter)

    def lookup(self):
        cdef list letters = self.letters
        for index, letter in enumerate(letters):
            print(letters[index])  # PLR1736


cdef sequence_reassigned(list letters, list other):
    for index, letter in enumerate(letters):
        letters = other
        print(letters[index])


cdef index_reassigned(list letters):
    for index, letter in enumerate(letters):
        index += 1
        print(letters[index])


cdef ignored_value(list letters):
    for index, _ in enumerate(letters):
        print(letters[index])

# Cdef function with lookup
cdef cdef_lookup(list items):
    for i, item in enumerate(items):
        print(items[i])  # PLR1736

# Cpdef function with lookup
cpdef cpdef_lookup(list items):
    for i, item in enumerate(items):
        print(items[i])  # PLR1736

# Cdef class method
cdef class LookupClass:
    def lookup_method(self, list items):
        for i, item in enumerate(items):
            print(items[i])  # PLR1736


# A loop variable with a C type holds a converted copy of the item, so `items[i]` can't be
# replaced by it.
cdef c_typed_local_value(list items):
    cdef double value
    for i, value in enumerate(items):
        print(items[i])


cpdef cpdef_typed_local_value(list items):
    cdef double value
    for i, value in enumerate(items):
        print(items[i])


cdef c_typed_parameter_value(list items, int value):
    for i, value in enumerate(items):
        print(items[i])


def def_typed_parameter_value(list items, int value):
    for i, value in enumerate(items):
        print(items[i])


cdef class TypedValue:
    def method(self, list items):
        cdef int value
        for i, value in enumerate(items):
            print(items[i])


# A variable of type `object` is the item itself.
cdef object_typed_parameter_value(list items, object value):
    for i, value in enumerate(items):
        print(items[i])  # PLR1736


import cython


# Keyword declarations: `object` is a Python object, `cython.int` a C type.
def declared_object_keyword(items):
    cython.declare(value=object)
    for i, value in enumerate(items):
        print(items[i])  # PLR1736


def declared_c_int_keyword(items):
    cython.declare(value=cython.int)
    for i, value in enumerate(items):
        print(items[i])


def shadowed_declare(items):
    cython = object()
    cython.declare(value=cython.int)
    for i, value in enumerate(items):
        print(items[i])  # PLR1736


from cython import int as cint


def annotated_local(list items):
    value: cython.int
    for i, value in enumerate(items):
        print(items[i])


def annotated_parameter(list items, value: cint):
    for i, value in enumerate(items):
        print(items[i])


cpdef annotated_c_parameter(list items, value: cython.double):
    for i, value in enumerate(items):
        print(items[i])


def later_declaration(list items):
    for i, value in enumerate(items):
        print(items[i])
    cdef int value


def later_annotation(list items):
    for i, value in enumerate(items):
        print(items[i])
    value: cint


def declared_comprehension(list items):
    cdef int value
    return [items[i] for i, value in enumerate(items)]


def later_declared_comprehension(list items):
    result = [items[i] for i, value in enumerate(items)]
    cdef int value
    return result


def list_parameter(list items, list value):
    for i, value in enumerate(items):
        print(items[i])  # PLR1736


def object_annotation(list items):
    value: cython.object
    for i, value in enumerate(items):
        print(items[i])  # PLR1736


def object_comprehension(list items):
    cdef object value
    return [items[i] for i, value in enumerate(items)]  # PLR1736


def nested_declaration_is_not_local(list items):
    def inner():
        cdef int value
    for i, value in enumerate(items):
        print(items[i])  # PLR1736
