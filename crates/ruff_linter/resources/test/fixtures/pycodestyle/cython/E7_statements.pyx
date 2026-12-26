cimport cython


def comparisons(a, b):
    # E711, E712: comparing against a singleton with `==`.
    if a == None:  # E711
        pass
    if b != None:  # E711
        pass
    if a == True:  # E712
        pass
    # E713, E714: negating a membership or identity test.
    if not a in b:  # E713
        pass
    if not a is b:  # E714
        pass
    # E721: comparing types instead of using `isinstance`.
    if type(a) == type(b):  # E721
        pass


cdef int compare_typed(object a):
    """C function bodies hold ordinary Python statements, so the same rules apply."""
    if a == None:  # E711
        return 1
    return 0


def handlers():
    try:
        pass
    # E722: a bare `except` is as broad in Cython as in Python.
    except:  # E722
        pass


# E731: binding a lambda to a name.
square = lambda x: x * x  # E731


def ambiguous_python_names(l, I, O):  # E741
    # E741: `l`, `I` and `O` are as hard to read in Cython as in Python.
    l = 1  # E741
    for I in range(l):  # E741
        pass
    with open("f") as O:  # E741
        pass
    return lambda l: l  # E741


cdef int l = 0  # E741
cdef void ambiguous_c_declaration(  # E302
    int l,  # E741
):
    # E741 reads the `cdef int l` above and this C parameter as it reads Python names.
    pass


# E742: an ambiguous class name.
class I:  # E742
    pass


cdef class O:  # E742
    pass


# E743: an ambiguous function name.
def l():  # E743
    pass


cdef int I():  # E743
    return 0


@ cython.cfunc  # E204
# E204: whitespace after the `@` of a decorator.
def decorated() -> cython.int:
    return 0
