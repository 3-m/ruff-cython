from typing import TypedDict

# Positive case: TypedDict functional form
Person = TypedDict("Person", {"name": str, "age": int})  # UP013

# Cython context: TypedDict in module scope (accessible to cpdef)
UserInfo = TypedDict("UserInfo", {"id": int, "email": str})  # UP013

# Should not fire: TypedDict class syntax
class PersonClass(TypedDict):
    name: str
    age: int

class UserClass(TypedDict):
    id: int
    email: str

# cdef function using TypedDict
cdef object cdef_typed_dict():
    BadDict = TypedDict("BadDict", {"key": str})  # UP013
    return BadDict

# cpdef function
cpdef object cpdef_typed_dict():
    Another = TypedDict("Another", {"val": int})  # UP013
    return Another

# In cdef class
cdef class TypedDictClass:
    cdef method(self):
        LocalDict = TypedDict("Local", {"x": float})  # UP013
        return LocalDict
    
    cpdef method2(self):
        ClassDict = TypedDict("ClassDict", {"y": str})  # UP013
        return ClassDict
