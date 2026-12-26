from typing import Optional

def mutable_default(value=[]):  # B006
    return value

cdef mutable_arg_cdef(x=[]):  # B006
    return x

cpdef mutable_arg_cpdef(x=[]):  # B006
    return x

# A `list` parameter holds a Python object, so its default is shared between calls.
cdef typed_list_arg(list x=[]):  # B006
    return x

# No diagnostic: an `int` parameter holds a C value, not a shared Python object.
cdef typed_c_int_arg(int x=5):
    return x

# A union annotation is always a Python object, so its default is shared between calls.
cdef object union_arg(value: list | None = []):  # B006
    return value

cdef object optional_arg(value: Optional[list] = []):  # B006
    return value

cdef class ClassWithDefault:
    def __init__(self, lst=[]):  # B006
        self.lst = lst

    cpdef method(self, d={}):  # B006
        return d
