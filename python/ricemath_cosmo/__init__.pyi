from dataclasses import dataclass

__version__: str

class LibraryNotFoundError(OSError): ...

class CosmoError(Exception):
    status: int
    status_name: str
    name: str
    reason: str
    def __init__(self, status: int, name: str = "", reason: str = "") -> None: ...

class InvalidInputError(CosmoError): ...
class NoValueError(CosmoError): ...
class NoConvergenceError(CosmoError): ...

@dataclass(frozen=True)
class Lambda: ...

@dataclass(frozen=True)
class ConstantW:
    w: float

@dataclass(frozen=True)
class W0Wa:
    w0: float
    wa: float

@dataclass(frozen=True)
class ModelValues:
    h0: float
    om0: float
    ode0: float
    ogamma0: float
    onu0: float
    or0: float
    ok0: float
    flat: bool

@dataclass(frozen=True)
class Cosmology:
    parameters: tuple[float, ...]
    @classmethod
    def flat(
        cls,
        h0: float,
        om0: float,
        dark_energy: Lambda | ConstantW | W0Wa = ...,
        t_cmb0: float = 0.0,
        n_eff: float = 0.0,
    ) -> Cosmology: ...
    @classmethod
    def curved(
        cls,
        h0: float,
        om0: float,
        ode0: float,
        dark_energy: Lambda | ConstantW | W0Wa = ...,
        t_cmb0: float = 0.0,
        n_eff: float = 0.0,
    ) -> Cosmology: ...

def model_values(model: Cosmology) -> ModelValues: ...
def model_values_f32(model: Cosmology) -> ModelValues: ...
def e_function(model: Cosmology, z: float) -> float: ...
def e_function_f32(model: Cosmology, z: float) -> float: ...
def inv_e_function(model: Cosmology, z: float) -> float: ...
def inv_e_function_f32(model: Cosmology, z: float) -> float: ...
def hubble_parameter(model: Cosmology, z: float) -> float: ...
def hubble_parameter_f32(model: Cosmology, z: float) -> float: ...
def comoving_distance(model: Cosmology, z: float) -> float: ...
def comoving_distance_f32(model: Cosmology, z: float) -> float: ...
def luminosity_distance(model: Cosmology, z: float) -> float: ...
def luminosity_distance_f32(model: Cosmology, z: float) -> float: ...
def angular_diameter_distance(model: Cosmology, z: float) -> float: ...
def angular_diameter_distance_f32(model: Cosmology, z: float) -> float: ...
