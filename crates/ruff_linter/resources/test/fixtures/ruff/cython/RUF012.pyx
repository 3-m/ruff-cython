# not-applicable(cpdef): Cython rejects nested classes in cpdef functions ("closures inside cpdef functions not yet supported").

from typing import ClassVar


class PythonBad:
    values: list[int] = []  # RUF012


class PythonOk:
    values: tuple[int, ...] = ()  # no diagnostic
    class_values: ClassVar[list[int]] = []  # no diagnostic


cdef void cdef_scope():
    class CdefBad:
        values: list[int] = []  # RUF012


cpdef void cpdef_scope():
    pass


# In a `cdef class` body, an assignment is stored on the type and shared by every instance.
cdef class Shared:
    py_items = []  # RUF012
    annotated_items: list = []  # RUF012
    mapping = {}  # RUF012
    chained = other = []  # RUF012
    immutable_items = ()  # no diagnostic
    class_items: ClassVar[list] = []  # no diagnostic

    def method(self):
        class MethodBad:
            values: list[int] = []  # RUF012


# A declaration gives each instance its own field, so nothing is shared.
cdef class Fields:
    cdef list declared_items  # no diagnostic
    cdef public dict declared_mapping  # no diagnostic
    annotated_field: list  # no diagnostic
