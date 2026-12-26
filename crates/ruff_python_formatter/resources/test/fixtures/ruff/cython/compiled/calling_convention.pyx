# A calling convention belongs to the declarator it is written on. Cython accepts it on a pointer
# only inside parentheses, so it must not move out of the group.
cdef extern from *:
    int (__cdecl *handler)(int)
    ctypedef void (__stdcall *callback)(int)  # Trailing comment.
    int __stdcall direct(int)
