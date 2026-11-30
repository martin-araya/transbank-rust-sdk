# Investigación: Validación de strings y longitudes (`ValidationUtil` / `StringUtils`)

## Fuentes primarias
- `src/main/java/cl/transbank/util/ValidationUtil.java`
- `src/main/java/cl/transbank/util/StringUtils.java`

## Trampas semánticas detectadas
1. **`StringUtils.isEmpty(str)`**: `str == null || str.trim().length() == 0`.
   - Java `String.trim()` elimina únicamente caracteres con código `<= '\u0020'` (ASCII control + espacio `' '`), NO whitespace Unicode como `\u00A0` (NBSP).
2. **`ValidationUtil.hasText(value, valueName)`**:
   - Lanza `IllegalArgumentException("'" + valueName + "' can't be null or white space")`.
3. **`ValidationUtil.hasTextWithMaxLength(value, length, valueName)`**:
   - Verifica `hasText`, luego `value.length() > length` (en Java, `.length()` cuenta unidades de código UTF-16).
   - Lanza `IllegalArgumentException("'" + valueName + "' is too long, the maximum length is " + length)`.
4. **`ValidationUtil.hasTextTrimWithMaxLength(value, length, valueName)`**:
   - Verifica `hasText`, luego `value.length() > value.trim().length()` → `"'" + valueName + "' has spaces at the begining or the end"` (conservar typo histórico `"begining"` si se exige paridad exacta en `diff`), luego longitud máxima.
5. **`ValidationUtil.hasElements(list, valueName)`**:
   - Verifica `list == null || list.isEmpty()` → `"list '" + valueName + "' can't be null or empty"`.
