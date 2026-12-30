# Firma opcional. Solo acepta un certificado de firma de código del usuario elegido por huella.
function Obtener-CertificadoPulzeh([string]$Huella) {
    if($Huella -notmatch '^[A-Fa-f0-9]{40}$'){throw 'Indica la huella completa del certificado del almacén personal'}
    $certificados=@(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
        Where-Object { $_.Thumbprint -eq $Huella -and $_.HasPrivateKey -and $_.NotBefore -le (Get-Date) -and $_.NotAfter -gt (Get-Date) })
    if($certificados.Count -ne 1){throw 'No se encontró un certificado de firma vigente con su clave privada'}
    $cert=$certificados[0]
    if($cert.Issuer -eq $cert.Subject){throw 'Se requiere un certificado emitido por una entidad certificadora'}
    return $cert
}
function Firmar-PaquetePulzeh([string]$Ruta,[System.Security.Cryptography.X509Certificates.X509Certificate2]$Certificado) {
    if(!$Certificado){throw 'No se especificó un certificado para la firma'}
    $resultado=Set-AuthenticodeSignature -LiteralPath $Ruta -Certificate $Certificado -HashAlgorithm SHA256
    if($resultado.Status -ne 'Valid'){throw "Windows rechazó la firma de $Ruta"}
    $comprobacion=Get-AuthenticodeSignature -LiteralPath $Ruta
    if($comprobacion.Status -ne 'Valid' -or $comprobacion.SignerCertificate.Thumbprint -ne $Certificado.Thumbprint){throw 'La firma final no se pudo validar'}
}
