from conan import ConanFile
from conan.tools.files import copy, get, download
from conan.errors import ConanInvalidConfiguration
import os


class GoldyConan(ConanFile):
    name = "goldy"
    version = "0.3.0"
    license = "MIT"
    author = "Goldy Contributors"
    url = "https://github.com/koubaa/goldy"
    homepage = "https://github.com/koubaa/goldy"
    description = "Modern GPU library with Slang shader support"
    topics = ("gpu", "graphics", "vulkan", "rendering", "slang")
    
    
    settings = "os", "compiler", "build_type", "arch"
    options = {
        "shared": [True, False],
    }
    default_options = {
        "shared": True,
    }
    
    _binary_info = {
        ("Windows", "x86_64"): {
            "url": "https://github.com/koubaa/goldy/releases/download/v0.2.0/goldy_ffi-windows-x64.zip",
            "sha256": "UPDATE_AFTER_GITHUB_RELEASE",
        },
        ("Linux", "x86_64"): {
            "url": "https://github.com/koubaa/goldy/releases/download/v0.2.0/goldy_ffi-linux-x64.tar.gz",
            "sha256": "UPDATE_AFTER_GITHUB_RELEASE",
        },
        ("Macos", "x86_64"): {
            "url": "https://github.com/koubaa/goldy/releases/download/v0.2.0/goldy_ffi-macos-x64.tar.gz",
            "sha256": "UPDATE_AFTER_GITHUB_RELEASE",
        },
        ("Macos", "armv8"): {
            "url": "https://github.com/koubaa/goldy/releases/download/v0.2.0/goldy_ffi-macos-arm64.tar.gz",
            "sha256": "UPDATE_AFTER_GITHUB_RELEASE",
        },
    }
    
    def validate(self):
        key = (str(self.settings.os), str(self.settings.arch))
        if key not in self._binary_info:
            raise ConanInvalidConfiguration(
                f"goldy does not support {self.settings.os} {self.settings.arch}. "
                f"Supported: Windows x86_64, Linux x86_64, macOS x86_64/arm64"
            )
        if not self.options.shared:
            raise ConanInvalidConfiguration(
                "goldy only supports shared library builds"
            )
    
    def source(self):
        get(self, 
            url=f"https://github.com/koubaa/goldy/archive/refs/tags/v{self.version}.tar.gz",
            strip_root=True)
    
    def build(self):
        key = (str(self.settings.os), str(self.settings.arch))
        binary_info = self._binary_info[key]
        
        self.output.info(f"Downloading pre-built goldy_ffi for {key}...")
        
        filename = binary_info["url"].split("/")[-1]
        
        download(self, 
                 url=binary_info["url"], 
                 filename=filename)
        
        if filename.endswith(".zip"):
            import zipfile
            with zipfile.ZipFile(filename, 'r') as zip_ref:
                zip_ref.extractall("binary")
        else:
            import tarfile
            with tarfile.open(filename, 'r:gz') as tar_ref:
                tar_ref.extractall("binary")
    
    _slang_platform = {
        ("Windows", "x86_64"): "windows-x86_64",
        ("Linux", "x86_64"): "linux-x86_64",
        ("Linux", "armv8"): "linux-aarch64",
        ("Macos", "x86_64"): "macos-x86_64",
        ("Macos", "armv8"): "macos-aarch64",
    }
    
    def package(self):
        copy(self, "LICENSE", src=self.source_folder,
             dst=os.path.join(self.package_folder, "licenses"))
        
        copy(self, "*.h", src=os.path.join(self.source_folder, "cpp", "include"),
             dst=os.path.join(self.package_folder, "include"))
        copy(self, "*.hpp", src=os.path.join(self.source_folder, "cpp", "include"),
             dst=os.path.join(self.package_folder, "include"))
        
        binary_dir = os.path.join(self.build_folder, "binary")
        
        key = (str(self.settings.os), str(self.settings.arch))
        slang_platform = self._slang_platform.get(key)
        slang_src_dir = os.path.join(self.source_folder, "slang", "bin", slang_platform) if slang_platform else None
        
        if self.settings.os == "Windows":
            copy(self, "goldy_ffi.dll", src=os.path.join(binary_dir, "lib"),
                 dst=os.path.join(self.package_folder, "bin"))
            copy(self, "goldy_ffi.dll.lib", src=os.path.join(binary_dir, "lib"),
                 dst=os.path.join(self.package_folder, "lib"))
            old_path = os.path.join(self.package_folder, "lib", "goldy_ffi.dll.lib")
            new_path = os.path.join(self.package_folder, "lib", "goldy_ffi.lib")
            if os.path.exists(old_path):
                os.rename(old_path, new_path)
            if slang_src_dir and os.path.exists(slang_src_dir):
                copy(self, "*.dll", src=slang_src_dir,
                     dst=os.path.join(self.package_folder, "bin"))
        elif self.settings.os == "Linux":
            copy(self, "libgoldy_ffi.so", src=os.path.join(binary_dir, "lib"),
                 dst=os.path.join(self.package_folder, "lib"))
            if slang_src_dir and os.path.exists(slang_src_dir):
                copy(self, "*.so", src=slang_src_dir,
                     dst=os.path.join(self.package_folder, "lib"))
        elif self.settings.os == "Macos":
            copy(self, "libgoldy_ffi.dylib", src=os.path.join(binary_dir, "lib"),
                 dst=os.path.join(self.package_folder, "lib"))
            if slang_src_dir and os.path.exists(slang_src_dir):
                copy(self, "*.dylib", src=slang_src_dir,
                     dst=os.path.join(self.package_folder, "lib"))
    
    def package_info(self):
        self.cpp_info.set_property("cmake_file_name", "goldy")
        self.cpp_info.set_property("cmake_target_name", "goldy::goldy")
        
        self.cpp_info.components["goldy-headers"].includedirs = ["include"]
        
        self.cpp_info.components["goldy-ffi"].libs = ["goldy_ffi"]
        self.cpp_info.components["goldy-ffi"].set_property("cmake_target_name", "goldy::ffi")
        
        self.cpp_info.components["goldy-headers"].requires = ["goldy-ffi"]
        
        self.cpp_info.set_property("cmake_find_mode", "config")
        
        if self.settings.os == "Windows":
            self.runenv_info.append_path("PATH", os.path.join(self.package_folder, "bin"))
