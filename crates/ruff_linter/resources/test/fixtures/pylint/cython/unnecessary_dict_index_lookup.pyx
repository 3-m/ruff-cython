# Test PLR1733: unnecessary-dict-index-lookup

# Plain Python case: should fire
FRUITS = {"apple": 1, "orange": 10}

for fruit_name, fruit_count in FRUITS.items():
    print(FRUITS[fruit_name])  # PLR1733

# Cython function context
def check_dict():
    data = {"a": 1, "b": 2}
    for key, val in data.items():
        print(data[key])  # PLR1733

# Cython cdef context
cdef check_dict_cdef():
    data = {"x": 10, "y": 20}
    for k, v in data.items():
        result = data[k]  # PLR1733
        return result

# Cython cpdef context
cpdef check_dict_cpdef():
    data = {"p": 1, "q": 2}
    for k, v in data.items():
        result = data[k]  # PLR1733
        return result

# Cython cdef class
cdef class DictChecker:
    def check(self):
        data = {"m": 1, "n": 2}
        for k, v in data.items():
            result = data[k]  # PLR1733
            return result

# Cdef function
cdef check_in_cdef():
    d = {"1": "a", "2": "b"}
    for key, val in d.items():
        print(d[key])  # PLR1733

# Cpdef function
cpdef check_in_cpdef():
    d = {"3": "c", "4": "d"}
    for key, val in d.items():
        print(d[key])  # PLR1733

# Cdef class method
cdef class CheckerClass:
    def check_method(self):
        d = {"5": "e", "6": "f"}
        for key, val in d.items():
            print(d[key])  # PLR1733


# C values are converted copies, not interchangeable with the dictionary item.
def converted_local(dict d):
    cdef int value
    for key, value in d.items():
        print(d[key])


cpdef converted_parameter(dict d, double value):
    for key, value in d.items():
        print(d[key])


def later_declaration(dict d):
    for key, value in d.items():
        print(d[key])
    cdef int value


import cython as cy
from cython import int as cint


def annotated_local(dict d):
    value: cy.int
    for key, value in d.items():
        print(d[key])


def annotated_parameter(dict d, value: cint):
    for key, value in d.items():
        print(d[key])


def declared_value(dict d):
    cy.declare(value=cy.int)
    for key, value in d.items():
        print(d[key])


def shadowed_declare(dict d):
    cy = object()
    cy.declare(value=cy.int)
    for key, value in d.items():
        print(d[key])  # PLR1733


def declared_comprehension(dict d):
    cdef int value
    return [d[key] for key, value in d.items()]


def object_local(dict d):
    cdef object value
    for key, value in d.items():
        print(d[key])  # PLR1733


def list_parameter(dict d, list value):
    for key, value in d.items():
        print(d[key])  # PLR1733


def object_annotation(dict d):
    value: cy.object
    for key, value in d.items():
        print(d[key])  # PLR1733


def object_comprehension(dict d):
    cdef object value
    return [d[key] for key, value in d.items()]  # PLR1733
