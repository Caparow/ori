import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Budget implements BaboonGeneratedLatest {
    private readonly _adopted: bigint | undefined;
    private readonly _used: bigint;
    private readonly _cap: bigint | undefined;
    private readonly _deadline: string | undefined;
    private readonly _open: bigint;

    constructor(adopted: bigint | undefined, used: bigint, cap: bigint | undefined, deadline: string | undefined, open: bigint) {
        this._adopted = adopted
        this._used = used
        this._cap = cap
        this._deadline = deadline
        this._open = open
    }

    public get adopted(): bigint | undefined {
        return this._adopted;
    }
    public get used(): bigint {
        return this._used;
    }
    public get cap(): bigint | undefined {
        return this._cap;
    }
    public get deadline(): string | undefined {
        return this._deadline;
    }
    public get open(): bigint {
        return this._open;
    }

    public toJSON(): Record<string, unknown> {
        return {
            adopted: this._adopted !== undefined ? this._adopted : undefined,
            used: this._used,
            cap: this._cap !== undefined ? this._cap : undefined,
            deadline: this._deadline !== undefined ? this._deadline : undefined,
            open: this._open
        };
    }

    public with(overrides: {adopted?: bigint | undefined; used?: bigint; cap?: bigint | undefined; deadline?: string | undefined; open?: bigint}): Budget {
        return new Budget(
            'adopted' in overrides ? overrides.adopted! : this._adopted,
            'used' in overrides ? overrides.used! : this._used,
            'cap' in overrides ? overrides.cap! : this._cap,
            'deadline' in overrides ? overrides.deadline! : this._deadline,
            'open' in overrides ? overrides.open! : this._open
        );
    }

    public static fromPlain(obj: {adopted: bigint | undefined; used: bigint; cap: bigint | undefined; deadline: string | undefined; open: bigint}): Budget {
        return new Budget(
            obj.adopted,
            obj.used,
            obj.cap,
            obj.deadline,
            obj.open
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Budget.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Budget.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Budget'
    public baboonTypeIdentifier() {
        return Budget.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Budget.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Budget.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Budget.BaboonMinReaderVersions
    }
    public static jsonCodec(): Budget_JsonCodec {
        return Budget_JsonCodec.instance
    }
    public static binCodec(): Budget_UEBACodec {
        return Budget_UEBACodec.instance
    }
}

export class Budget_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Budget): unknown {
        if (this !== Budget_JsonCodec.lazyInstance.value) {
          return Budget_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "adopted": value.adopted === undefined ? null : value.adopted.toString(),
            "used": value.used.toString(),
            "cap": value.cap === undefined ? null : value.cap.toString(),
            "deadline": value.deadline === undefined ? null : value.deadline,
            "open": value.open.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Budget {
        if (this !== Budget_JsonCodec .lazyInstance.value) {
            return Budget_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Budget (
            obj["adopted"] === undefined || obj["adopted"] === null ? undefined : obj["adopted"] === undefined || obj["adopted"] === null ? undefined : BaboonInt64.read(obj["adopted"], "i64/u64"),
            BaboonInt64.read(obj["used"], "i64/u64"),
            obj["cap"] === undefined || obj["cap"] === null ? undefined : obj["cap"] === undefined || obj["cap"] === null ? undefined : BaboonInt64.read(obj["cap"], "i64/u64"),
            obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] as string,
            BaboonInt64.read(obj["open"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Budget_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Budget_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Budget'
    public baboonTypeIdentifier() {
        return Budget_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Budget_JsonCodec())
    public static get instance(): Budget_JsonCodec {
        return Budget_JsonCodec.lazyInstance.value
    }
}

export class Budget_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Budget, writer: BaboonBinWriter): void {
        if (this !== Budget_UEBACodec.lazyInstance.value) {
            Budget_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.adopted === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.adopted);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.used);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.cap === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.cap);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.deadline === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.deadline);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.open);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.adopted === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.adopted);
            }
            BinTools.writeI64(writer, value.used);
            if (value.cap === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.cap);
            }
            if (value.deadline === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.deadline);
            }
            BinTools.writeI64(writer, value.open);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Budget {
        if (this !== Budget_UEBACodec .lazyInstance.value) {
            return Budget_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const adopted = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const used = BinTools.readI64(reader);
        const cap = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const deadline = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const open = BinTools.readI64(reader);
        return new Budget(
            adopted,
            used,
            cap,
            deadline,
            open,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Budget_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Budget_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Budget'
    public baboonTypeIdentifier() {
        return Budget_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Budget_UEBACodec())
    public static get instance(): Budget_UEBACodec {
        return Budget_UEBACodec.lazyInstance.value
    }
}