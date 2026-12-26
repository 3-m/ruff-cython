# Bodyless methods follow the naming rules of method definitions.
ctypedef int Count

cdef class Methods:
    cdef int BAD_METHOD(this, int BAD_ARG)  # N802, N803, N805
    cpdef int CP_METHOD(this, int BAD_ARG)  # N802, N803, N805
    cdef int *BAD_POINTER_RETURN(this)  # N802, N805
    cdef int good_method(self, int good_arg)
    cdef int unnamed(self, int, Count)  # no diagnostic for unnamed parameters
    cdef int unnamed_receiver(Methods)  # no diagnostic for an unnamed parameter
    cdef int unnamed_builtin(list)  # no diagnostic for an unnamed builtin type
    cdef int (*callback)(int BAD_CALLBACK_ARG)  # no method diagnostics

    @staticmethod
    cdef int static_method(int first)  # no N805

    @classmethod
    cdef int class_method(cls)  # no N805

    @classmethod
    cdef int bad_class_method(klass)  # N804

cdef int BAD_FUNCTION(int BAD_ARG)  # N802, N803, no N805

# Foreign names and their parameters are not ours to rename.
cdef extern from *:
    int FOREIGN_FUNCTION(int BAD_ARG)
    cdef class external_module.External [object ExternalObject]:
        cdef int FOREIGN_METHOD(this, int BAD_ARG)

cdef extern int ANOTHER_FOREIGN(int BAD_ARG)

cdef extern class external_module.AnotherExternal [object AnotherExternalObject]:
    cdef int FOREIGN_METHOD(this, int BAD_ARG)

# A wildcard cimport may supply an unnamed parameter's type.
from foreign_types cimport *

cdef int unnamed_imported(IMPORTED_TYPE)  # no N803
cdef int named_imported(IMPORTED_TYPE BAD_ARG)  # N803
