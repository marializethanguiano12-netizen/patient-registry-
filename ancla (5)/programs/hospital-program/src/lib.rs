use anchor_lang::prelude::*;

declare_id!("2qt8G6PfKTa1e9RYVGmxCqT1iERT2i7T1tWPRx7erxnx");

#[program]
pub mod hospital_program {
    use super::*;

    // CREATE - Registrar paciente
    pub fn registrar_paciente(
        ctx: Context<RegisterPatient>,
        nombre: String,
        edad: u8,
        diagnostico: String,
    ) -> Result<()> {

        let paciente = &mut ctx.accounts.patient_account;

        paciente.owner = *ctx.accounts.owner.key;
        paciente.nombre = nombre;
        paciente.edad = edad;
        paciente.historial = diagnostico;

        msg!("Paciente {} registrado correctamente", paciente.nombre);

        Ok(())
    }

    // UPDATE - Actualizar historial médico
    pub fn actualizar_historial(
        ctx: Context<UpdatePatient>,
        _nombre: String,
        nuevo_historial: String,
    ) -> Result<()> {

        let paciente = &mut ctx.accounts.patient_account;

        paciente.historial = nuevo_historial;

        msg!("Historial actualizado para {}", paciente.nombre);

        Ok(())
    }

    // DELETE - Eliminar registro
    pub fn eliminar_paciente(
        _ctx: Context<DeletePatient>,
        nombre: String,
    ) -> Result<()> {

        msg!("Paciente {} eliminado del sistema", nombre);

        Ok(())
    }
}

// --------- ESTRUCTURA DE DATOS ---------

#[account]
#[derive(InitSpace)]
pub struct PatientAccount {

    pub owner: Pubkey,

    #[max_len(32)]
    pub nombre: String,

    pub edad: u8,

    #[max_len(200)]
    pub historial: String,
}

// --------- CONTEXTOS ---------

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct RegisterPatient<'info> {

    #[account(
        init,
        seeds = [nombre.as_bytes(), owner.key().as_ref()],
        bump,
        payer = owner,
        space = 8 + PatientAccount::INIT_SPACE
    )]
    pub patient_account: Account<'info, PatientAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct UpdatePatient<'info> {

    #[account(
        mut,
        seeds = [nombre.as_bytes(), owner.key().as_ref()],
        bump,
        has_one = owner
    )]
    pub patient_account: Account<'info, PatientAccount>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct DeletePatient<'info> {

    #[account(
        mut,
        seeds = [nombre.as_bytes(), owner.key().as_ref()],
        bump,
        close = owner
    )]
    pub patient_account: Account<'info, PatientAccount>,

    pub owner: Signer<'info>,
}


