use alloy_sol_types::sol;

sol! {
    struct PublicValuesStruct {
        bytes timestamp;
        bytes PCR0;
        bytes PCR1;
        bytes PCR2;
        bytes pub_key;
        bytes pub_key_attestation;
        bytes user_data_size;
        bytes user_data;
    }
}
