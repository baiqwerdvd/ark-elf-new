from pathlib import Path
import re


def camel_to_snake(name: str) -> str:
    """CamelCase -> snake_case"""
    s1 = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s1).lower()


def convert_cs_to_rust(cs_code: str) -> str:
    rust_lines = []
    version_attrs = []
    struct_name = None

    for line in cs_code.splitlines():
        line = line.strip()

        # 找 struct 名字
        m = re.match(r"public\s+partial\s+record\s+struct\s+(\w+)", line)
        if m:
            struct_name = m.group(1)
            continue

        # 匹配 [VersionCondition(...)]
        if line.startswith("[VersionCondition"):
            # 提取括号内的内容
            m = re.search(r"\[VersionCondition\((.*?)\)\]", line)
            if m:
                inner = m.group(1)
                attrs = re.findall(r'(\w+)\s*=\s*"([\d\.]+)"', inner)
                if attrs:
                    conds = [f'{camel_to_snake(cond)} = "{val}"' for cond, val in attrs]
                    version_attrs.append(
                        f"    #[version_condition({', '.join(conds)})]"
                    )
            continue

        if line.startswith("[NativeInteger]"):
            version_attrs.append("    #[versioned_struct(native_integer)]")

        # 匹配字段 public <type> <name> { get; private set; }
        m = re.match(r"public\s+(\w+)\s+(\w+)\s*{\s*get;\s*private\s*set;\s*}", line)
        if m:
            ty, name = m.groups()
            if ty == "int":
                rust_ty = "i32"
            elif ty == "uint":
                rust_ty = "u32"
            elif ty == "bool":
                rust_ty = "bool"
            elif ty == "ushort":
                rust_ty = "u16"
            elif ty == "short":
                rust_ty = "i16"
            else:
                rust_ty = ty

            rust_name = camel_to_snake(name)

            rust_lines.extend(version_attrs)
            version_attrs = []

            rust_lines.append(f"    pub {rust_name}: {rust_ty},")
            continue

        # 匹配字段 public Pointer<Il2CppMethodPointer> GenericAdjustorThunks;
        # public <type> <name>;
        m = re.match(r"public\s+([\w<>]+)\s+(\w+)\s*;", line)
        if m:
            ty, name = m.groups()
            rust_ty = (
                f"Pointer<{camel_to_snake(ty)}>"
                if ty == "Pointer<Il2CppMethodPointer>"
                else camel_to_snake(ty)
            )

            if ty == "int":
                rust_ty = "i32"
            elif ty == "uint":
                rust_ty = "u32"
            elif ty == "bool":
                rust_ty = "bool"
            elif ty == "ushort":
                rust_ty = "u16"
            elif ty == "short":
                rust_ty = "i16"
            else:
                rust_ty = ty

            rust_name = camel_to_snake(name)
            rust_lines.extend(version_attrs)
            version_attrs = []

            rust_lines.append(f"    pub {rust_name}: {rust_ty},")
            continue

    if not struct_name:
        raise ValueError("没找到 struct 名字，请确认输入代码格式。")

    # 生成 Rust 代码
    rust_code = [
        "use versioned_serialization::{StructVersion, VersionedStruct};",
        "",
        "#[derive(Debug, Default, Clone, VersionedStruct, serde::Serialize, serde::Deserialize, GetSize)]",
        "#[repr(C)]",
        f"pub struct {struct_name} {{",
    ]
    rust_code.extend(rust_lines)
    rust_code.append("}")
    return "\n".join(rust_code)


if __name__ == "__main__":
    target = "Il2CppTypeEnum"
    data = Path(f"./tools/{target}.cs").read_text(encoding="utf-8")
    rust_code = convert_cs_to_rust(data)
    with open(f"./tools/{camel_to_snake(target)}.rs", "w", encoding="utf-8") as f:
        f.write(rust_code)
